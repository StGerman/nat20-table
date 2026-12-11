// DEPRECATED(CON-56): drop: the action card's own words; the app writes them (N22 dropped by Stas,
// 2026-12-11).
//! The action card's words for the two lines that are the seat's own, not engine options
//! (AGT-70): Move… and End turn; and an option's cost in the turn budget's words (TS
//! `game/src/table/guide.ts`, CON-53). Every engine option brings its own text, the rule's
//! `summary` from core, so no rule text lives here.

use nat20_api_contract::ActionCost;
use nat20_seat_contract::Language;

use crate::words::Ui;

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

/// What an option costs, in the turn budget's words: "Action", "Bonus Action · level 1 slot"
/// (TS `costText`).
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
    (!parts.is_empty()).then(|| parts.join(" · "))
}
