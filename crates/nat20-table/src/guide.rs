// DEPRECATED(CON-87): drop: the action card's own words; the app writes them (N22 dropped by Stas,
// 2026-12-11).
//! The action card's words for the two lines that are the seat's own, not engine options
//! (AGT-70): Move… and End turn; and an option's cost in the turn budget's words (TS
//! `game/src/table/guide.ts`, CON-53). Every engine option brings its own text, the rule's
//! `summary` from core, so no rule text lives here.

use nat20_api_contract::{ActionCost, ReactionOption};
use nat20_seat_contract::Language;

use crate::seat_lines::ru_dictionary;
use crate::words::{Ui, titled};

/// The seat's own line ids.
pub const SEAT_LINE_IDS: [&str; 2] = ["move", "end_turn"];

/// The card's text for a choice: the engine's summary for an option, ours for Move and End turn
/// (TS `cardText`).
pub fn card_text(id: &str, summary: Option<&str>, lang: Language) -> Option<String> {
    if let Some(summary) = summary {
        return Some(summary.to_owned());
    }
    let panel = Ui(lang).panel();
    match id {
        "move" => Some(panel.move_card().to_owned()),
        "end_turn" => Some(panel.end_turn_card().to_owned()),
        _ => None,
    }
}

/// A pool's name by its sheet id: `monk.focus_point` is "Focus Point".
fn pool_name(id: &str, lang: Language) -> String {
    let own = id.rsplit('.').next().unwrap_or(id);
    match ru_dictionary().things.get(id) {
        Some(name) if lang == Language::Ru => name.clone(),
        _ => titled(own),
    }
}

/// What an option costs, in the turn budget's words: "Action", "Bonus Action · level 1 slot",
/// "spends 1 Focus Point" (TS `costText`).
pub fn cost_text(cost: Option<&ActionCost>, lang: Language) -> Option<String> {
    let cost = cost?;
    let panel = Ui(lang).panel();
    let mut parts: Vec<String> = Vec::new();
    if cost.action > 0 {
        parts.push(panel.action().to_owned());
    }
    if cost.bonus_action > 0 {
        parts.push(panel.bonus_action().to_owned());
    }
    if cost.reaction > 0 {
        parts.push(panel.reaction_word().to_owned());
    }
    if let Some(level) = cost.spell_slot.filter(|l| *l > 0) {
        parts.push(panel.slot(i64::from(level)));
    }
    if let Some(pool) = &cost.pool {
        parts.push(panel.spends(&pool_name(&pool.id, lang), pool.amount));
    }
    (!parts.is_empty()).then(|| parts.join(" · "))
}

/// A reaction as it is offered, under `name`: with what it costs beyond the reaction, so a smite
/// cast free and a smite that spends a slot don't read the same. A free cast's own pool isn't
/// named beside "free this time", nor one that has the option's name (Indomitable).
pub fn reaction_label(option: &ReactionOption, name: &str, lang: Language) -> String {
    let levelled = option
        .option_id
        .0
        .strip_prefix("cast/")
        .is_some_and(|spell| spell.contains('/'));
    let mut spent = option.cost.clone();
    if let Some(cost) = &mut spent {
        cost.pool
            .take_if(|pool| levelled || pool_name(&pool.id, lang) == name);
    }
    let Some(mut cost) = cost_text(spent.as_ref(), lang) else {
        return name.to_owned();
    };
    if levelled && spent.is_some_and(|c| c.spell_slot.is_none()) {
        cost = format!("{cost} · {}", Ui(lang).panel().no_slot());
    }
    format!("{name} ({cost})")
}

#[cfg(test)]
mod tests {
    use nat20_api_contract::OptionId;

    use super::*;

    #[test]
    fn a_smites_two_offers_read_apart() {
        let label = |id: &str, spell_slot: Option<u8>, spends: bool, lang| {
            let option = ReactionOption {
                choice: 0,
                option_id: OptionId(id.into()),
                name: String::new(),
                cost: spends.then_some(ActionCost {
                    action: 0,
                    bonus_action: 1,
                    reaction: 0,
                    movement_ft: 0,
                    spell_slot,
                    pool: None,
                }),
            };
            reaction_label(&option, "Smite", lang)
        };
        let smite = "cast/divine_smite/1";
        assert_eq!(
            label(smite, None, true, Language::En),
            "Smite (Bonus Action · free this time)"
        );
        assert_eq!(
            label(smite, Some(1), true, Language::En),
            "Smite (Bonus Action · level 1 slot)"
        );
        assert_eq!(
            label(smite, None, true, Language::Ru),
            "Smite (Быстрое действие · в этот раз даром)"
        );
        assert_eq!(
            label("opportunity_attack", None, false, Language::En),
            "Smite"
        );
    }

    #[test]
    fn a_pools_cost_is_named_once() {
        let label = |id: &str, name: &str, pool: &str, lang| {
            let option: ReactionOption = serde_json::from_value(serde_json::json!({
                "choice": 0, "option_id": id, "name": name,
                "cost": {"action": 0, "bonus_action": 0, "reaction": 0, "movement_ft": 0,
                    "pool": {"id": pool, "amount": 1}}
            }))
            .expect("an offer");
            reaction_label(&option, name, lang)
        };
        let redirect = "monk/deflect_attacks_redirect";
        assert_eq!(
            label(redirect, "Send It Back", "monk.focus_point", Language::En),
            "Send It Back (spends 1 Focus Point)"
        );
        assert_eq!(
            label(redirect, "Вернуть удар", "monk.focus_point", Language::Ru),
            "Вернуть удар (тратит: Очки сосредоточения, 1)"
        );
        assert_eq!(
            label(
                "fighter/indomitable",
                "Indomitable",
                "fighter.indomitable",
                Language::En
            ),
            "Indomitable"
        );
    }
}
