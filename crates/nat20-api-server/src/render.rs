//! Event text: one sentence per event, rendered from the event as the viewer sees it, so the
//! text can never carry a number the view type left out (CLAUDE.md Rule 3).

use nat20_api_contract::{
    AgainstKind, ArrivalPurse, CardCame, CarriedItem, Coins, CombatOverReason, CompelledKind,
    CompulsionEndReason, ConcentrationEndReason, DamagePart, DamageType, DiceRolled, EventKind,
    Form, FormReason, Handle, LedgerGoods, LedgerReason, LeftHow, LifeState, Lodging, MarkKind,
    Mode, RollKind, RollOutcome, RollView, Side,
};

/// The sentence for one event.
pub fn text(kind: &EventKind) -> String {
    match kind {
        EventKind::CombatStarted { .. }
        | EventKind::CombatOver { .. }
        | EventKind::Surrendered { .. }
        | EventKind::TurnedHostile { .. }
        | EventKind::Fled { .. }
        | EventKind::Round { .. }
        | EventKind::TurnStart { .. }
        | EventKind::TurnEnd { .. }
        | EventKind::Action { .. }
        | EventKind::ActionDropped { .. }
        | EventKind::DamageTaken { .. }
        | EventKind::Healed { .. }
        | EventKind::HitPoints { .. }
        | EventKind::LifeState { .. } => fight_text(kind),
        EventKind::EffectStarted {
            compelled: Some(_), ..
        }
        | EventKind::EffectEnded {
            reason: Some(_), ..
        }
        | EventKind::TurnDriven { .. } => hold_text(kind),
        EventKind::ConditionAdded { .. }
        | EventKind::ConditionRemoved { .. }
        | EventKind::ConditionImmune { .. } => condition_text(kind),
        EventKind::FormChanged {
            actor,
            form,
            was,
            reason,
        } => form_text(&actor.0, form.as_ref().or(was.as_ref()), *reason),
        EventKind::Roll { .. }
        | EventKind::CheckResolved { .. }
        | EventKind::ConcentrationStarted { .. }
        | EventKind::ConcentrationEnded { .. }
        | EventKind::EffectStarted { .. }
        | EventKind::EffectEnded { .. }
        | EventKind::Rest { .. }
        | EventKind::XpAwarded { .. }
        | EventKind::LeveledUp { .. }
        | EventKind::SpellsPrepared { .. } => state_text(kind),
        EventKind::Ledger { .. }
        | EventKind::TheftNoticed { .. }
        | EventKind::ItemDropped { .. }
        | EventKind::ItemPlaced { .. }
        | EventKind::Searched { .. }
        | EventKind::LeftBehind { .. }
        | EventKind::ItemPickedUp { .. }
        | EventKind::ItemEquipped { .. }
        | EventKind::ItemUnequipped { .. }
        | EventKind::Attuned { .. }
        | EventKind::AttunementEnded { .. }
        | EventKind::ItemDestroyed { .. }
        | EventKind::ItemUsed { .. } => item_text(kind),
        EventKind::SessionStarted { .. }
        | EventKind::SceneLoaded { .. }
        | EventKind::SceneStands { .. }
        | EventKind::Moved { .. }
        | EventKind::MarkLaid { .. }
        | EventKind::MarkNoticed { .. }
        | EventKind::MarkGone { .. }
        | EventKind::Spawned { .. }
        | EventKind::CreaturePlaced { .. }
        | EventKind::NpcNamed { .. }
        | EventKind::SceneEnded { .. }
        | EventKind::FlagSet { .. }
        | EventKind::HazardTriggered { .. }
        | EventKind::DeedRemembered { .. } => scene_text(kind),
        EventKind::Traveled { .. }
        | EventKind::PlaceDiscovered { .. }
        | EventKind::Night { .. }
        | EventKind::CargoChanged { .. }
        | EventKind::TimeLost { .. }
        | EventKind::TimePassed { .. }
        | EventKind::TripToStart { .. }
        | EventKind::ScoutAhead { .. }
        | EventKind::ScoutLooked { .. }
        | EventKind::EscortSettled { .. } => journey_text(kind),
        EventKind::CardDrawn { .. }
        | EventKind::CardAdvice { .. }
        | EventKind::CardResolved { .. }
        | EventKind::CardOwnMove { .. }
        | EventKind::OwnMoveSet { .. }
        | EventKind::OwnMoveRan { .. }
        | EventKind::CardsOffered { .. }
        | EventKind::CardPicked { .. }
        | EventKind::CardShown { .. } => card_text(kind),
    }
}

/// How a hold on a creature ended.
fn own_again(reason: CompulsionEndReason) -> &'static str {
    match reason {
        CompulsionEndReason::Resisted => "breaks free.",
        CompulsionEndReason::ZeroHitPoints => "falls, and the hold on them is gone.",
        CompulsionEndReason::FightOver => "is their own again: the fight is over.",
        CompulsionEndReason::SourceGone => "is their own again: nobody is left to hold them.",
        CompulsionEndReason::HurtBySource => {
            "is their own again: the side that held them hurt them."
        }
        CompulsionEndReason::Completed => "has done what they were told, and is their own again.",
        CompulsionEndReason::Released => "is let go.",
        CompulsionEndReason::RanOut => "is their own again.",
    }
}

/// A fight's course: who fights, whose turn it is, what they do and what it costs.
fn fight_text(kind: &EventKind) -> String {
    match kind {
        EventKind::CombatStarted { participants } => {
            format!("Combat begins: {}.", list(participants))
        }
        EventKind::CombatOver { winner, reason } => match (reason, winner) {
            (CombatOverReason::Surrender, _) => {
                "Combat is over: the other side surrendered.".into()
            }
            (CombatOverReason::Fled, _) => "Combat is over: the other side fled.".into(),
            (CombatOverReason::Scenario, _) => "Combat is over.".into(),
            (CombatOverReason::Truce, _) => "Combat is over: neither side fights on.".into(),
            (CombatOverReason::SideDown, Some(side)) => {
                format!("Combat is over. The {} side wins.", side_word(*side))
            }
            (CombatOverReason::SideDown, None) => {
                "Combat is over with nobody left standing.".into()
            }
        },
        EventKind::Surrendered { handles } => format!(
            "{} {}.",
            list(handles),
            if handles.len() == 1 {
                "surrenders"
            } else {
                "surrender"
            }
        ),
        EventKind::TurnedHostile { handles } => format!(
            "{} {} hostile.",
            list(handles),
            if handles.len() == 1 { "turns" } else { "turn" }
        ),
        EventKind::Fled { handles } => format!(
            "{} {}.",
            list(handles),
            if handles.len() == 1 { "flees" } else { "flee" }
        ),
        EventKind::Round { number } => format!("Round {number} begins."),
        EventKind::TurnStart { actor } => format!("{actor}'s turn.", actor = actor.0),
        EventKind::TurnEnd { actor } => format!("{}'s turn ends.", actor.0),
        EventKind::Action {
            actor,
            name,
            targets,
            ..
        } => {
            if targets.is_empty() || targets == std::slice::from_ref(actor) {
                format!("{} uses {name}.", actor.0)
            } else {
                format!("{} uses {name} on {}.", actor.0, list(targets))
            }
        }
        EventKind::ActionDropped { actor, name, .. } => {
            format!("{} moves but doesn't get to use {name}.", actor.0)
        }
        EventKind::DamageTaken {
            target,
            amount,
            damage_type,
            parts,
            ..
        } => {
            if parts.is_empty() {
                format!(
                    "{} takes {amount} {} damage.",
                    target.0,
                    damage_word(*damage_type)
                )
            } else {
                format!(
                    "{} takes {amount} damage: {}.",
                    target.0,
                    damage_parts(parts)
                )
            }
        }
        EventKind::Healed { target, amount, .. } => {
            format!("{} regains {amount} Hit Points.", target.0)
        }
        EventKind::HitPoints {
            target,
            hp,
            hp_max,
            temp_hp,
        } => {
            if *temp_hp > 0 {
                format!(
                    "{} has {hp}/{hp_max} Hit Points and {temp_hp} temporary.",
                    target.0
                )
            } else {
                format!("{} has {hp}/{hp_max} Hit Points.", target.0)
            }
        }
        EventKind::LifeState { target, state } => {
            format!("{} is {}.", target.0, life_state(*state))
        }
        other => unreachable!("not a fight event: {other:?}"),
    }
}

/// A condition laid, ended or kept off.
fn condition_text(kind: &EventKind) -> String {
    match kind {
        EventKind::ConditionAdded {
            target,
            condition,
            by,
            ..
        } => match by {
            Some(by) => format!(
                "{} is now {} by {}.",
                target.0,
                snake_words(condition),
                by.0
            ),
            None => format!("{} is now {}.", target.0, snake_words(condition)),
        },
        EventKind::ConditionRemoved {
            target, condition, ..
        } => format!("{} is no longer {}.", target.0, snake_words(condition)),
        EventKind::ConditionImmune {
            target,
            condition,
            source,
        } => format!(
            "{} is not {}: what {} did does not take.",
            target.0,
            snake_words(condition),
            source.0
        ),
        other => unreachable!("not a condition event: {other:?}"),
    }
}

/// A Beast's shape taken or gone.
fn form_text(who: &str, form: Option<&Form>, reason: FormReason) -> String {
    let beast = form.map_or_else(|| "beast".to_owned(), |f| f.name.to_lowercase());
    let article = if beast.starts_with(['a', 'e', 'i', 'o', 'u']) {
        "an"
    } else {
        "a"
    };
    match reason {
        FormReason::Taken => format!("{who} takes the shape of {article} {beast}."),
        FormReason::Left => format!("{who} is no longer {article} {beast}."),
        FormReason::Expired => {
            format!("The shape runs out: {who} is no longer {article} {beast}.")
        }
        FormReason::Dropped => format!("The {beast}'s shape falls away from {who}."),
    }
}

/// A roll or check, and what lasts on a creature.
fn state_text(kind: &EventKind) -> String {
    match kind {
        EventKind::Roll { roll } => {
            let (roller, label) = match roll {
                RollView::Full { roller, label, .. } | RollView::Player { roller, label, .. } => {
                    (roller, label)
                }
            };
            format!("{} rolls {label}: {}.", roller.0, roll_summary(roll))
        }
        EventKind::CheckResolved { actor, success, .. } => format!(
            "{}'s check {}.",
            actor.0,
            if *success { "succeeds" } else { "fails" }
        ),
        EventKind::ConcentrationStarted { actor, spell } => {
            format!("{} concentrates on {}.", actor.0, spell_name(spell))
        }
        EventKind::ConcentrationEnded {
            actor,
            spell,
            reason,
        } => format!(
            "{} stops concentrating on {}{}.",
            actor.0,
            spell_name(spell),
            match reason {
                ConcentrationEndReason::Replaced => " to cast another spell",
                ConcentrationEndReason::FailedSave => " after a failed save",
                ConcentrationEndReason::Incapacitated => ", incapacitated",
                ConcentrationEndReason::Expired => " as it runs out",
                ConcentrationEndReason::Ended => "",
            }
        ),
        EventKind::EffectStarted { .. } | EventKind::EffectEnded { .. } => effect_text(kind),
        EventKind::Rest { participants, rest } => format!(
            "{} {} a {} rest.",
            list(participants),
            if participants.len() == 1 {
                "finishes"
            } else {
                "finish"
            },
            snake_words(rest)
        ),
        EventKind::XpAwarded {
            actor,
            xp,
            total,
            can_level_up,
            reason,
            half_for,
            rest_for,
        } => format!(
            "{} gains {xp} XP{}, {total} in all{}{}{}.",
            actor.0,
            if reason.is_some() {
                " for the story"
            } else {
                ""
            },
            if *can_level_up {
                ", enough for the next level"
            } else {
                ""
            },
            if half_for.is_empty() {
                String::new()
            } else {
                format!("; half for {}", list(half_for))
            },
            if rest_for.is_empty() {
                String::new()
            } else {
                format!("; the rest for {}", list(rest_for))
            }
        ),
        EventKind::LeveledUp { actor, level } => format!("{} reaches level {level}.", actor.0),
        EventKind::SpellsPrepared { actor } => {
            format!("{} has other spells ready.", actor.0)
        }
        other => unreachable!("not a state event: {other:?}"),
    }
}

/// A lasting effect that begins or ends; fire is told as fire, and a leg as a leg.
fn effect_text(kind: &EventKind) -> String {
    match kind {
        EventKind::EffectStarted { target, effect, .. } if effect == "burning" => {
            format!("{} is on fire.", target.0)
        }
        EventKind::EffectEnded { target, effect, .. } if effect == "burning" => {
            format!("{} is no longer on fire.", target.0)
        }
        EventKind::EffectStarted { target, effect, .. } if effect == "injury/broken_leg" => {
            format!("{} has a broken leg.", target.0)
        }
        EventKind::EffectEnded { target, effect, .. } if effect == "injury/broken_leg" => {
            format!("{}'s broken leg is whole again.", target.0)
        }
        EventKind::EffectStarted { target, effect, .. } if effect == "injury/sick" => {
            format!("{} is ill.", target.0)
        }
        EventKind::EffectEnded { target, effect, .. } if effect == "injury/sick" => {
            format!("{} is well again.", target.0)
        }
        EventKind::EffectStarted {
            target,
            name,
            source,
            ..
        } if target != source => format!("{} is under {} from {}.", target.0, name, source.0),
        EventKind::EffectStarted { target, name, .. } => format!("{} is under {}.", target.0, name),
        EventKind::EffectEnded { target, name, .. } => {
            format!("{} is no longer under {}.", target.0, name)
        }
        other => unreachable!("not an effect's event: {other:?}"),
    }
}

/// Whose body is not their own, and when it is again (protocol §4.22).
fn hold_text(kind: &EventKind) -> String {
    match kind {
        EventKind::EffectStarted {
            target,
            source,
            compelled: Some(compelled),
            ..
        } => match (&compelled.kind, &compelled.words) {
            (_, Some(words)) => {
                format!(
                    "{} is held to {}'s words: \u{201c}{words}\u{201d}",
                    target.0, source.0
                )
            }
            (CompelledKind::Word, None) => {
                format!("{} is held to {}'s word.", target.0, source.0)
            }
            (CompelledKind::Possession, None) => {
                format!("{} has {}'s body.", source.0, target.0)
            }
            (CompelledKind::Curse, None) => {
                format!("{}'s curse has {}'s body.", source.0, target.0)
            }
        },
        EventKind::EffectEnded {
            target,
            reason: Some(reason),
            ..
        } => format!("{} {}", target.0, own_again(*reason)),
        EventKind::TurnDriven { actor, by, .. } => {
            format!("This turn is not {}'s own: {} drives it.", actor.0, by.0)
        }
        other => unreachable!("not a hold's event: {other:?}"),
    }
}

/// Things and coins that change hands or place.
fn item_text(kind: &EventKind) -> String {
    match kind {
        EventKind::Ledger {
            from,
            to,
            what,
            reason,
            ..
        } => {
            let goods = goods_words(what);
            match reason {
                LedgerReason::Trade => format!("{from} gives {to} {goods}."),
                LedgerReason::Theft => format!("{to} steals {goods} from {from}, unseen."),
                LedgerReason::Loot => format!("{to} takes {goods} from {from}."),
                LedgerReason::Wage => format!("{from} pays {to} {goods} in wages."),
                LedgerReason::Toll => format!("{from} pays {goods} in toll."),
                LedgerReason::Inn => format!("{from} pays the inn {goods}."),
                LedgerReason::Reward => format!("{to} is rewarded with {goods}."),
            }
        }
        EventKind::TheftNoticed { thief, target } => {
            format!(
                "{} catches {} reaching for their things.",
                target.0, thief.0
            )
        }
        EventKind::ItemDropped { actor, item, .. } => {
            format!("{} drops a {}.", actor.0, item_name(item))
        }
        EventKind::ItemPlaced { item, at, .. } => {
            format!("A {} lies at {at}.", item_name(item))
        }
        EventKind::Searched {
            actor,
            from,
            coins,
            items,
        } => {
            let found = found_words(coins, items);
            if found.is_empty() {
                format!("{} searches {} and finds nothing.", actor.0, from.0)
            } else {
                format!(
                    "{} searches {} and finds {}.",
                    actor.0,
                    from.0,
                    found.join(", ")
                )
            }
        }
        EventKind::LeftBehind { handle, how, .. } => match how {
            LeftHow::Bound => format!("{} is left behind, tied up.", handle.0),
            LeftHow::Unbound => format!("{} is left behind, untied.", handle.0),
            LeftHow::Released => format!("{} is let go.", handle.0),
        },
        EventKind::ItemPickedUp { actor, item, .. } => {
            format!("{} picks up a {}.", actor.0, item_name(item))
        }
        EventKind::ItemEquipped { actor, item } => {
            format!("{} equips a {}.", actor.0, item_name(item))
        }
        EventKind::ItemUnequipped { actor, item } => {
            format!("{} puts away a {}.", actor.0, item_name(item))
        }
        EventKind::Attuned { actor, item } => {
            format!("{} is attuned to the {} now.", actor.0, item_name(item))
        }
        EventKind::AttunementEnded { actor, item, .. } => {
            format!(
                "{} is no longer attuned to the {}.",
                actor.0,
                item_name(item)
            )
        }
        EventKind::ItemDestroyed { actor, item } => {
            format!("{}'s {} is destroyed.", actor.0, item_name(item))
        }
        EventKind::ItemUsed {
            actor,
            item,
            target,
        } => {
            if actor == target && lights(item) {
                format!("{} lights a {}.", actor.0, item_name(item))
            } else if !drunk(item) {
                format!("{} uses a {}.", actor.0, item_name(item))
            } else if actor == target {
                format!("{} drinks a {}.", actor.0, item_name(item))
            } else {
                format!("{} gives {} a {}.", actor.0, target.0, item_name(item))
            }
        }
        other => unreachable!("not a item event: {other:?}"),
    }
}

/// The session and what happens in a scene outside a fight's rules.
fn scene_text(kind: &EventKind) -> String {
    match kind {
        EventKind::SessionStarted {
            seed,
            protocol_version,
        } => format!("Session started (protocol {protocol_version}, seed {seed})."),
        EventKind::SceneLoaded { scene_id, mode } => {
            format!("Scene {scene_id} loaded in {} mode.", mode_word(*mode))
        }
        EventKind::SceneStands { variant, .. } => {
            format!("This visit to the scene has its variant {variant}.")
        }
        EventKind::Moved {
            actor,
            pulled: Some(true),
            ..
        } => format!("{} is dragged closer.", actor.0),
        EventKind::Moved {
            actor,
            forced: Some(true),
            ..
        } => format!("{} is sent flying.", actor.0),
        EventKind::Moved { actor, anchor, .. } => match anchor {
            Some(anchor) => format!("{} moves to {anchor}.", actor.0),
            None => format!("{} moves.", actor.0),
        },
        EventKind::MarkLaid {
            name,
            mark_kind: MarkKind::Sound,
            ..
        } => format!("Something is heard: {name}."),
        EventKind::MarkLaid { name, .. } => format!("Something is seen: {name}."),
        EventKind::MarkNoticed { name, noticed, .. } if noticed.is_empty() => {
            format!("Nobody notices this now: {name}.")
        }
        EventKind::MarkNoticed { name, noticed, .. } => {
            format!("Noticed by {}: {name}.", list(noticed))
        }
        EventKind::MarkGone { name, .. } => format!("It is gone: {name}."),
        EventKind::Spawned { handles, .. } => format!(
            "{} {}.",
            list(handles),
            if handles.len() == 1 {
                "appears"
            } else {
                "appear"
            }
        ),
        EventKind::CreaturePlaced { handle, .. } => format!("{} appears.", handle.0),
        EventKind::NpcNamed { npcs, placed } => {
            if placed.is_empty() {
                format!("The DM names {}.", npcs.join(", "))
            } else {
                let placed: Vec<&str> = placed.iter().map(|h| h.0.as_str()).collect();
                let verb = if placed.len() == 1 { "stands" } else { "stand" };
                format!(
                    "The DM names {}; {} now {verb} in the scene.",
                    npcs.join(", "),
                    placed.join(", ")
                )
            }
        }
        EventKind::SceneEnded { ending } => format!("The scene ends: {ending}."),
        EventKind::FlagSet { flag } => format!("Flag {flag} is set."),
        EventKind::HazardTriggered { hazard_id, actor } => {
            format!("{} sets off {hazard_id}.", actor.0)
        }
        EventKind::DeedRemembered { deed, by, .. } => {
            if by.is_empty() {
                format!("The world remembers {deed}.")
            } else {
                let by: Vec<&str> = by.iter().map(|h| h.0.as_str()).collect();
                format!("The world remembers {deed}, by {}.", by.join(", "))
            }
        }
        other => unreachable!("not a scene event: {other:?}"),
    }
}

/// The road: travel, nights, time and the caravan.
fn journey_text(kind: &EventKind) -> String {
    match kind {
        EventKind::Traveled { leg } => {
            if leg.arrived {
                format!(
                    "The caravan travels {} miles along {} and arrives.",
                    leg.miles, leg.road
                )
            } else {
                format!(
                    "The caravan travels {} miles along {} and stops on the road for the day.",
                    leg.miles, leg.road
                )
            }
        }
        EventKind::PlaceDiscovered { name, .. } => format!("The party finds {name}."),
        EventKind::Night { night } => {
            let place = match night.lodging {
                Lodging::Inn => "at the inn",
                Lodging::Camp => "in camp",
            };
            format!(
                "The party spends the night {place}; {} wake rested.",
                if night.rested.is_empty() {
                    "none".to_string()
                } else {
                    night
                        .rested
                        .iter()
                        .map(|h| h.0.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                }
            )
        }
        EventKind::CargoChanged { good, change } => {
            if *change >= 0 {
                format!("The caravan gains {change} {good}.")
            } else {
                format!("The caravan loses {} {good}.", change.unsigned_abs())
            }
        }
        EventKind::TimeLost { minutes } => format!("The party loses {minutes} minutes."),
        EventKind::TimePassed { minutes, clock } => format!(
            "{minutes} minutes pass; it is day {}, {}.",
            clock.day,
            snake_words(&clock.watch)
        ),
        EventKind::TripToStart { from, days } => match days {
            0 => format!("The new contract starts where the last one ended, at {from}."),
            1 => format!("The party travels one day from {from} to the new contract's start."),
            n => format!("The party travels {n} days from {from} to the new contract's start."),
        },
        EventKind::ScoutAhead { actor } => {
            format!("{} walks ahead of the caravan as the scout.", actor.0)
        }
        EventKind::ScoutLooked { actor, saw, .. } => {
            if *saw {
                format!("{} spots what waits ahead.", actor.0)
            } else {
                format!("{} looks ahead and misses what waits there.", actor.0)
            }
        }
        EventKind::EscortSettled { destination, purse } => match purse {
            ArrivalPurse::Owner => {
                format!(
                    "The caravan reaches {destination}; the Blades are paid what they are owed."
                )
            }
            ArrivalPurse::Carried => format!(
                "The caravan reaches {destination}; the Blades are paid from the purse they carried in."
            ),
            ArrivalPurse::Shared => format!(
                "The caravan reaches {destination}; the purse was shared out, and nothing more is paid."
            ),
        },
        other => unreachable!("not a journey event: {other:?}"),
    }
}

/// A road card, from the draw to its end.
fn card_text(kind: &EventKind) -> String {
    match kind {
        EventKind::CardDrawn {
            card_text, choices, ..
        } => format!(
            "A road card: {card_text} ({})",
            choices
                .iter()
                .map(|c| c.text.as_str())
                .collect::<Vec<_>>()
                .join(" / ")
        ),
        EventKind::CardAdvice { actor, choice } => format!("{} says: {choice}.", actor.0),
        EventKind::CardResolved { choice, .. } => format!("The card is decided: {choice}."),
        EventKind::CardOwnMove { actor, words, .. } => {
            format!("{} says something else: {words}", actor.0)
        }
        EventKind::OwnMoveSet {
            card,
            actor,
            success,
            failure,
            ..
        } => match failure {
            Some(failure) => format!(
                "{}'s own move on {card}: a success brings {success}, a failure {failure}.",
                actor.0
            ),
            None => format!(
                "{}'s own move on {card}: a success brings {success}; a failure brings no choice.",
                actor.0
            ),
        },
        EventKind::OwnMoveRan { choice, roll, .. } => match (choice, roll) {
            (Some(choice), Some(_)) => format!("The own move brings {choice}."),
            (Some(choice), None) => {
                format!("The proposer is down: the own move brings {choice} without a roll.")
            }
            (None, Some(_)) => "The own move fails: no choice runs.".to_owned(),
            (None, None) => {
                "The proposer is down, or the roll could not be made: no choice runs.".to_owned()
            }
        },
        EventKind::CardsOffered { cards, .. } => {
            let ids: Vec<&str> = cards.iter().map(|c| c.id.as_str()).collect();
            format!("The road offers {}; the DM picks one.", ids.join(", "))
        }
        EventKind::CardPicked { card, came, .. } => match came {
            CardCame::DmPick => format!("The DM picks {card}."),
            CardCame::EnginePick => format!("The DM did not pick; the engine takes {card}."),
            CardCame::Soon => format!("{card} comes next, as an earlier choice set it."),
        },
        EventKind::CardShown { card, reads, .. } => {
            if reads.is_empty() {
                format!("{card} goes on the table.")
            } else {
                let deeds: Vec<&str> = reads.iter().map(|d| d.deed.as_str()).collect();
                format!("{card} goes on the table; it reads {}.", deeds.join(", "))
            }
        }
        other => unreachable!("not a card event: {other:?}"),
    }
}

/// The roll's arithmetic as this view shows it, e.g. `1d20 (14) +5 = 19 vs AC 15, hit` in the
/// full view and `1d20 (14) = 19, hit` in the player view. Transcripts quote this verbatim
/// after the roll's `[rN]` citation.
pub fn roll_summary(roll: &RollView) -> String {
    let (dice, modifiers, total, against, outcome) = match roll {
        RollView::Full {
            dice,
            modifiers,
            total,
            against,
            outcome,
            ..
        } => (dice, Some(modifiers), *total, against.as_ref(), *outcome),
        RollView::Player {
            dice,
            total,
            outcome,
            ..
        } => (dice, None, *total, None, *outcome),
    };
    let mut text = dice.iter().map(die).collect::<Vec<_>>().join(" + ");
    if let Some(modifiers) = modifiers {
        let flat: i32 = modifiers.iter().map(|m| m.value).sum();
        if flat != 0 || text.is_empty() {
            text.push_str(&format!(
                " {}{}",
                if flat < 0 { "-" } else { "+" },
                flat.abs()
            ));
        }
    }
    text.push_str(&format!(" = {total}"));
    if let Some(against) = against {
        let kind = match against.kind {
            AgainstKind::Ac => "AC",
            AgainstKind::Dc => "DC",
        };
        text.push_str(&format!(" vs {kind} {}", against.value));
    }
    if outcome != RollOutcome::Value {
        text.push_str(&format!(", {}", outcome_word(outcome)));
    }
    text
}

/// `1d20 (14)`, `2d6 (3, 5)`, or with Advantage `2d20 (14, 6, kept 14)`.
fn die(die: &DiceRolled) -> String {
    let results = die
        .results
        .iter()
        .map(|r| r.to_string())
        .collect::<Vec<_>>()
        .join(", ");
    let sum: i64 = die.results.iter().map(|r| *r as i64).sum();
    if die.kept as i64 == sum {
        format!("{} ({results})", die.dice)
    } else {
        format!("{} ({results}, kept {})", die.dice, die.kept)
    }
}

/// The outcome as a reader says it.
pub fn outcome_word(outcome: RollOutcome) -> &'static str {
    match outcome {
        RollOutcome::Hit => "hit",
        RollOutcome::CriticalHit => "critical hit",
        RollOutcome::Miss => "miss",
        RollOutcome::Success => "success",
        RollOutcome::Failure => "failure",
        RollOutcome::Value => "",
    }
}

/// A roll kind as a reader says it.
pub fn roll_kind_word(kind: RollKind) -> &'static str {
    match kind {
        RollKind::Attack => "attack roll",
        RollKind::SavingThrow => "saving throw",
        RollKind::AbilityCheck => "ability check",
        RollKind::SkillCheck => "skill check",
        RollKind::Initiative => "initiative",
        RollKind::Damage => "damage",
        RollKind::Healing => "healing",
        RollKind::DeathSave => "death saving throw",
        RollKind::Table => "table roll",
        RollKind::Recharge => "recharge roll",
        RollKind::ItemRecharge => "charges regained",
        RollKind::LastCharge => "last charge roll",
        RollKind::MirrorImage => "roll for the images",
        RollKind::DamageReduction => "damage reduction",
    }
}

/// `shield_of_faith` reads "Shield of Faith".
fn spell_name(spell: &str) -> String {
    crate::adapter::names::title(&spell.replace('_', " "))
}

/// `potion_of_healing` becomes `Potion of Healing`.
fn item_name(item: &str) -> String {
    crate::adapter::names::title(&item.replace('_', " "))
}

fn life_state(state: LifeState) -> &'static str {
    match state {
        LifeState::Conscious => "conscious",
        LifeState::Unconscious => "unconscious",
        LifeState::Stable => "stable",
        LifeState::KnockedOut => "out cold, but breathing",
        LifeState::Dead => "dead",
    }
}

fn side_word(side: Side) -> &'static str {
    match side {
        Side::Party => "party",
        Side::Hostile => "hostile",
        Side::Neutral => "neutral",
    }
}

fn mode_word(mode: Mode) -> &'static str {
    match mode {
        Mode::Explore => "explore",
        Mode::Combat => "combat",
    }
}

fn damage_word(kind: DamageType) -> String {
    snake_words(&kind)
}

/// `8 piercing and 2 force`; three read `4 slashing, 3 fire and 1 cold`.
fn damage_parts(parts: &[DamagePart]) -> String {
    let said: Vec<String> = parts
        .iter()
        .map(|p| format!("{} {}", p.amount, damage_word(p.damage_type)))
        .collect();
    match said.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
        _ => said.concat(),
    }
}

/// The serde name of a unit enum value, with spaces: `SleightOfHand` reads `sleight of hand`.
fn snake_words(value: &impl serde::Serialize) -> String {
    serde_json::to_value(value)
        .ok()
        .and_then(|v| v.as_str().map(|s| s.replace('_', " ")))
        .unwrap_or_default()
}

fn list(handles: &[Handle]) -> String {
    handles
        .iter()
        .map(|h| h.0.as_str())
        .collect::<Vec<_>>()
        .join(", ")
}

/// What a search turned up, thing by thing, the coins first; empty when nothing did.
fn found_words(coins: &Coins, items: &[CarriedItem]) -> Vec<String> {
    let mut found: Vec<String> = [
        (coins.pp, "platinum"),
        (coins.gp, "gold"),
        (coins.ep, "electrum"),
        (coins.sp, "silver"),
        (coins.cp, "copper"),
    ]
    .into_iter()
    .filter(|(n, _)| *n > 0)
    .map(|(n, metal)| format!("{n} {metal} piece{}", if n == 1 { "" } else { "s" }))
    .collect();
    found.extend(items.iter().map(|line| {
        goods_words(&LedgerGoods::Item {
            item: line.item.clone(),
            quantity: line.quantity,
        })
    }));
    found
}

/// Goods in words: coins as gold, silver and copper pieces (as a shopkeeper counts them), or an
/// item by name.
fn goods_words(what: &LedgerGoods) -> String {
    match what {
        LedgerGoods::Coins { copper } => {
            let (gp, sp, cp) = (copper / 100, copper % 100 / 10, copper % 10);
            let mut parts = Vec::new();
            for (n, word) in [(gp, "gold"), (sp, "silver"), (cp, "copper")] {
                if n > 0 {
                    parts.push(format!("{n} {word}"));
                }
            }
            let pieces = if gp + sp + cp == 1 { "piece" } else { "pieces" };
            format!("{} {pieces}", parts.join(", "))
        }
        LedgerGoods::Item { item, quantity } => {
            if *quantity == 1 {
                format!("a {}", item_name(item))
            } else {
                format!("{quantity} × {}", item_name(item))
            }
        }
    }
}

/// Whether an item is drunk, by its id: a thrown flask, a scroll or a poison for a blade is not.
fn drunk(item: &str) -> bool {
    let bare = item.rsplit(['.', ':']).next().unwrap_or(item);
    bare.starts_with("potion_") || matches!(bare, "philter_of_love" | "antitoxin")
}

/// Whether an item is a light one lights rather than drinks (a Torch, a Lamp, a Lantern).
fn lights(item: &str) -> bool {
    let bare = item.rsplit(['.', ':']).next().unwrap_or(item);
    matches!(
        bare,
        "torch" | "candle" | "lamp" | "lantern" | "hooded_lantern" | "bullseye_lantern"
    )
}
