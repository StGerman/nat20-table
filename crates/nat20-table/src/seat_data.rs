//! The data beside the seat's formatted text (AGT-140, Glass Table design §4.3; TS
//! `game/src/table/seat-data.ts`, CON-53): what a window draws roll tokens, the roll stage, the
//! lenses, the sheet and the card from. Every field is copied from a view the engine's projection
//! already made for the human's viewer (Rule 3): this module never builds a view and never reads
//! the DM's. Names are resolved here, as the seat shows them, so a window composes no sentence of
//! its own. The shapes are the seat wire's (`nat20_seat_contract`).

use std::collections::{BTreeMap, HashMap};

use nat20_api_contract::{
    CardPlayer, Event, EventKind, Handle, RejectReason, Sheet, State, TurnBudget,
    UnavailableOption, WorldPlayer,
};
use nat20_seat_contract::{
    Language, SeatAnchor, SeatCard, SeatCardChoice, SeatCardOwnMove, SeatCardSaid, SeatCardWho,
    SeatContract, SeatMark, SeatPositions, SeatRoad, SeatRoadPlace, SeatSheet, SeatUnavailable,
    SeatUse, TableEvent,
};
use serde_json::Value;

use crate::marks::Came;
use crate::seat_lines::SeatNames;
use crate::words::{refused_line, too_far, used_up};

/// The keys whose values name creatures or ledger holders in an engine event.
const HANDLE_KEYS: [&str; 17] = [
    "actor",
    "roller",
    "target",
    "targets",
    "participants",
    "by",
    "attacker",
    "creature",
    "handle",
    "handles",
    "reactor",
    "mover",
    "scout",
    "waiting_for",
    "provoked",
    "thief",
    "placed",
];

/// Values under those keys that name no creature: a road card's `target` (who decides).
const NOT_CREATURES: [&str; 2] = ["caravan", "blades"];

/// The seat's name for every creature an event names (its handles under the keys above), by
/// handle (TS `eventNames`).
pub fn event_names(event: &Event, names: &SeatNames) -> BTreeMap<String, String> {
    fn walk(
        value: &Value,
        key: Option<&str>,
        names: &SeatNames,
        shown: &mut BTreeMap<String, String>,
    ) {
        match value {
            Value::String(s) => {
                if key.is_some_and(|k| HANDLE_KEYS.contains(&k))
                    && !NOT_CREATURES.contains(&s.as_str())
                {
                    shown.insert(s.clone(), names.person(s));
                }
            }
            Value::Array(list) => list.iter().for_each(|v| walk(v, key, names, shown)),
            Value::Object(map) => map.iter().for_each(|(k, v)| walk(v, Some(k), names, shown)),
            _ => {}
        }
    }
    let mut shown = BTreeMap::new();
    if let Ok(value) = serde_json::to_value(event) {
        walk(&value, None, names, &mut shown);
    }
    match &event.kind {
        // `source` names a creature only on an effect; elsewhere it is what the dice or a modifier are for.
        EventKind::EffectStarted { source, .. } => {
            shown.insert(source.0.clone(), names.person(&source.0));
        }
        // A ledger entry's ends are holders (a character, an NPC, a wagon, a market, the world), named as the seat names them.
        EventKind::Ledger { from, to, .. } => {
            for holder in [from, to] {
                shown.insert(holder.clone(), names.who(holder));
            }
        }
        _ => {}
    }
    shown
}

/// The engine's own sentence for a walk past the turn's movement (adapter `reason_for`,
/// `InsufficientSpeed`).
const ENGINE_TOO_FAR: &str = "Not enough movement left this turn to get there.";

// DEPRECATED(CON-87): replace with the refusal's kind as data (too far, used up, the turn's action
// spent), which the app words (N22 dropped by Stas, 2026-12-11). `event_names` stays: the app names
// actors and rollers from an event's `names`.
/// The engine's `unavailable` options of a listing, in the seat's words: never the engine's own
/// sentence (nat20-app design §7.1). An `insufficient_resource` is told apart by the human's sheet
/// and the turn's budget: the move's own uses or spell slot at nothing is "used up", a walk is "too
/// far", and the rest is the turn's time, gone once the action or Bonus Action is spent (TS
/// `unavailableOf`).
pub fn unavailable_of(
    unavailable: &[UnavailableOption],
    budget: Option<&TurnBudget>,
    names: &SeatNames,
    sheet: Option<&Sheet>,
) -> Vec<SeatUnavailable> {
    let lang = if names.language == Language::En {
        Language::En
    } else {
        Language::Ru
    };
    let message = |option: &str, reason: RejectReason, engine: &str| -> String {
        if reason != RejectReason::InsufficientResource {
            return refused_line(lang, reason).to_owned();
        }
        if engine == ENGINE_TOO_FAR {
            return too_far(lang).to_owned();
        }
        if sheet.is_some_and(|s| is_used_up(option, s)) {
            return used_up(lang).to_owned();
        }
        if budget.is_some_and(|b| b.action == 0 || b.bonus_action == 0) {
            return refused_line(lang, RejectReason::ActionAlreadyUsed).to_owned();
        }
        used_up(lang).to_owned()
    };
    unavailable
        .iter()
        // A beast is not told of every spell it can't cast: its sheet says whose shape it is in.
        .filter(|u| u.reason != RejectReason::InBeastShape)
        .map(|u| SeatUnavailable {
            option: u.option_id.0.clone(),
            name: names.option(&u.option_id.0, &u.name),
            message: message(&u.option_id.0, u.reason, &u.message),
        })
        .collect()
}

/// Whether the option's own pool on the sheet is empty: `cast/<spell>/<level>` its slot, else the
/// feature's uses (`fighter/second_wind` → `fighter.second_wind`; TS `usedUp`).
fn is_used_up(option: &str, sheet: &Sheet) -> bool {
    let cast = option.strip_prefix("cast/").and_then(|rest| {
        let (spell, level) = rest.split_once('/')?;
        let digits = !level.is_empty() && level.bytes().all(|b| b.is_ascii_digit());
        (!spell.is_empty() && digits).then_some(level)
    });
    if let Some(level) = cast {
        let level: Option<u64> = level.parse().ok();
        return sheet
            .spell_slots
            .iter()
            .any(|s| Some(u64::from(s.level)) == level && s.remaining == 0);
    }
    // Moves whose pool is named apart from the move: a Cleric's and a Paladin's Channel Divinity.
    let pool = match option {
        "cleric/divine_spark" | "cleric/turn_undead" => "cleric.channel_divinity".to_owned(),
        "paladin/divine_sense" | "paladin/devotion/sacred_weapon" => {
            "paladin.channel_divinity".to_owned()
        }
        other => other.replace('/', "."),
    };
    sheet
        .resources
        .iter()
        .any(|r| r.id == pool && r.remaining == 0)
}

/// The human's limited uses and spell slots, from their own sheet (TS `usesOf`).
pub fn uses_of(sheet: &Sheet, names: &SeatNames) -> Vec<SeatUse> {
    let pools = sheet.resources.iter().map(|r| SeatUse {
        id: r.id.clone(),
        name: names.thing(&r.id, &r.name),
        remaining: r.remaining,
        max: r.max,
    });
    let slots = sheet.spell_slots.iter().map(|s| SeatUse {
        id: format!("spell_slot_{}", s.level),
        name: if names.language == Language::En {
            format!("Level {} spell slot", s.level)
        } else {
            format!("ячейка круга {}", s.level)
        },
        remaining: s.remaining,
        max: s.max,
    });
    pools.chain(slots).collect()
}

/// The human's own sheet as data (owner view), with the seat's name for each id in it (TS
/// `sheetData`), its things in their groups and its purse in words (CON-58). `taken` names, by
/// item id, whom the human took each thing from.
pub fn sheet_data(sheet: &Sheet, names: &SeatNames, taken: &BTreeMap<String, String>) -> SeatSheet {
    let mut shown = BTreeMap::new();
    shown.insert(sheet.handle.0.clone(), names.person(&sheet.handle.0));
    let things = sheet
        .equipment
        .iter()
        .map(|x| (&x.id, &x.name))
        .chain(sheet.features.iter().map(|x| (&x.id, &x.name)))
        .chain(sheet.tools.iter().map(|x| (&x.id, &x.name)))
        .chain(sheet.spells.iter().map(|x| (&x.id, &x.name)))
        .chain(sheet.resources.iter().map(|x| (&x.id, &x.name)))
        .chain(sheet.effects.iter().map(|x| (&x.id, &x.name)));
    for (id, name) in things {
        shown.insert(id.clone(), names.thing(id, name));
    }
    if let Some(form) = &sheet.form {
        shown.insert(form.id.clone(), crate::beasts::name(form, names.language));
    }
    for known in &sheet.revealed {
        shown.insert(known.about.0.clone(), names.person(&known.about.0));
    }
    if let Some(c) = &sheet.concentration {
        shown
            .entry(c.spell.clone())
            .or_insert_with(|| names.thing(&c.spell, &c.spell));
    }
    let spells = sheet.spells.iter().map(|x| (&x.id, &x.summary));
    let features = sheet.features.iter().map(|x| (&x.id, &x.summary));
    let told =
        spells
            .filter_map(|(id, line)| Some((id.clone(), names.spell_line(id, line.as_deref())?)))
            .chain(features.filter_map(|(id, line)| {
                Some((id.clone(), names.feature_line(id, line.as_deref())?))
            }))
            .collect();
    SeatSheet {
        sheet: sheet.clone(),
        shown,
        told,
        things: crate::things::things_of(sheet, names, taken),
        purse: Some(crate::things::purse_of(sheet, names.language)),
    }
}

// DEPRECATED(AGT-164): replace with `card_data`: the panel's data for a drawn scene's decision, its
// question and choices; the card format goes (F11; decision 0124).
/// The card the seat read, in the run's language: its text and each choice's words by id.
#[derive(Debug, Clone, Default)]
pub struct CardWords {
    /// The card's text.
    pub text: Option<String>,
    /// Each choice's words, by id.
    pub choices: Option<HashMap<String, String>>,
    /// The own move's words.
    pub own_move: Option<String>,
}

/// A road card as the human's own world view has it, in the seat's words (TS `cardData`).
pub fn card_data(
    card: &CardPlayer,
    decides: &str,
    names: &SeatNames,
    words: &CardWords,
    fell: Option<&str>,
) -> SeatCard {
    let choice_text = |id: &str| {
        words
            .choices
            .as_ref()
            .and_then(|c| c.get(id).cloned())
            .or_else(|| {
                card.choices
                    .iter()
                    .find(|c| c.id == id)
                    .map(|c| c.text.clone())
            })
            .unwrap_or_else(|| id.to_owned())
    };
    SeatCard {
        text: words.text.clone().unwrap_or_else(|| card.text.clone()),
        target: card.target,
        decides: decides.to_owned(),
        choices: card
            .choices
            .iter()
            .map(|c| SeatCardChoice {
                id: c.id.clone(),
                text: choice_text(&c.id),
            })
            .collect(),
        said: card
            .said
            .iter()
            .map(|s| SeatCardSaid {
                who: s.actor.clone(),
                name: names.person(&s.actor.0),
                choice: s.choice.clone(),
                text: choice_text(&s.choice),
            })
            .collect(),
        own_move: card.own_move.as_ref().map(|m| SeatCardOwnMove {
            who: m.actor.clone(),
            name: names.person(&m.actor.0),
            words: words.own_move.clone().filter(|w| !w.is_empty()),
        }),
        waiting_for: card
            .waiting_for
            .iter()
            .map(|h| SeatCardWho {
                who: h.clone(),
                name: names.person(&h.0),
            })
            .collect(),
        fell: fell.filter(|f| !f.is_empty()).map(str::to_owned),
    }
}

/// The road as data (the human's world view): where the caravan is, the trip's legs, the roads
/// and places discovered, the contract (TS `roadData`).
pub fn road_data(world: &WorldPlayer, names: &SeatNames) -> SeatRoad {
    SeatRoad {
        at: world.at.clone(),
        trip: world.trip.clone(),
        roads: world.roads.clone(),
        places: world
            .places
            .iter()
            .map(|p| SeatRoadPlace {
                id: p.id.clone(),
                name: names.place(&p.id, Some(&p.name)),
                kind: p.kind.clone(),
                market: p.market,
            })
            .collect(),
        contract: world.escort.as_ref().map(|e| SeatContract {
            escort: e.clone(),
            merchant_name: names.person(&e.merchant),
            destination_name: names.place(
                &e.destination,
                world
                    .places
                    .iter()
                    .find(|p| p.id == e.destination)
                    .map(|p| p.name.as_str()),
            ),
            blade_names: e
                .blades
                .iter()
                .map(|b| (b.handle.0.clone(), names.person(&b.handle.0)))
                .collect(),
        }),
    }
}

/// Where the human and every creature they perceive stand, and the scene's anchors, from their
/// own state; `None` for a DM view (TS `positionsOf`).
pub fn positions_of(state: &State, names: &SeatNames, came: &Came) -> Option<SeatPositions> {
    let State::Player {
        me,
        others,
        anchors,
        marks,
        ..
    } = state
    else {
        return None;
    };
    let seen = |h: &Handle| *h == me.handle || others.iter().any(|c| c.handle == *h);
    Some(SeatPositions {
        marks: marks
            .iter()
            .map(|m| SeatMark {
                handle: m.handle.0.clone(),
                name: m.name.clone(),
                kind: m.kind,
                position_ft: m.position_ft,
                noticed: m.noticed.iter().map(|h| h.0.clone()).collect(),
                came: came
                    .to(&m.handle)
                    .filter(|(who, _)| seen(who))
                    .map(|(who, from)| (who.0.clone(), *from))
                    .collect(),
            })
            .collect(),
        me: me.position_ft,
        creatures: others
            .iter()
            .map(|c| (c.handle.0.clone(), c.position_ft))
            .collect(),
        anchors: anchors
            .iter()
            .map(|a| SeatAnchor {
                id: a.id.clone(),
                name: names.anchor(&a.id, &a.name),
                position_ft: a.position_ft,
            })
            .collect(),
    })
}

// DEPRECATED(CON-109): drop: `State::show` then records the whole event in the input log, not a TS
// terminal's text (N01, N02 dropped by Stas, 2026-12-11).
/// The event as a terminal reads it: its text, with none of the data fields beside it (`event`,
/// `names`, `rolls`, `unavailable`, `uses`, `card`, `sheet`, `positions`, `road`, `death_saves`,
/// `place`, `map`; TS `textOnly`).
pub fn text_only(event: &TableEvent) -> TableEvent {
    let mut copy = event.clone();
    match &mut copy {
        TableEvent::Narration { rolls, .. } => *rolls = None,
        TableEvent::Engine { event, names, .. } => {
            *event = None;
            *names = None;
        }
        TableEvent::Options {
            unavailable,
            uses,
            card,
            ..
        } => {
            *unavailable = None;
            *uses = None;
            *card = None;
        }
        TableEvent::Info { sheet, card, .. } => {
            *sheet = None;
            *card = None;
        }
        TableEvent::Situation {
            positions,
            road,
            death_saves,
            place,
            map,
            search,
            light,
            ..
        } => {
            *positions = None;
            *road = None;
            *death_saves = None;
            *place = None;
            *map = None;
            *search = None;
            *light = None;
        }
        _ => {}
    }
    copy
}
