//! Compact text an agent reads, made from engine responses that were already projected for that
//! agent's viewer (Rule 3: projection happens in the engine; this module only formats; TS
//! `game/src/view.ts`, CON-53). Text instead of raw JSON keeps every turn's input small, which is
//! most of the latency and cost (M6 spec §7). The model reads these lines in every request, so
//! each one is the TS's to the character (design §7.2).
//!
//! Also `/sheet`, `/where` and `/map` in English, the day and place for the panel, and which
//! events a seat is told about. A value the engine sends as an enum is written by its wire name.

use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

use nat20_api_contract::{
    ActionOption, Aim, Attunement, CaravanView, CardDm, CardPlayer, CardTarget, CheckTest,
    CheckView, ClockView, DeedDm, EncounterView, EscortView, Event, EventKind, Handle,
    InPlainSight, ItemLine, LifeState, MarkView, NpcDm, NpcRemembers, PlaceKnown, ProficiencyLevel,
    ReachView, RoadKnown, RoadUnexplored, Sheet, SkillLine, SpawnView, Spot, State, Targeting,
    TripLegView, TurnBudget, UnplacedIllusion, WorldDm, WorldPlayer, WorldPosition,
};
use regex::Regex;
use serde::{Deserialize, Serialize};

use crate::words::titled;
use crate::{beasts, revealed_lines};

/// A value as the wire writes it: an enum's name, `"short_rest"`, `"critical_hit"`.
pub(crate) fn wire<T: Serialize>(value: &T) -> String {
    match serde_json::to_value(value) {
        Ok(serde_json::Value::String(s)) => s,
        Ok(other) => other.to_string(),
        Err(_) => String::new(),
    }
}

/// A wire name with its underscores as spaces: `"small_hours"` is "small hours".
pub(crate) fn spaced<T: Serialize>(value: &T) -> String {
    wire(value).replace('_', " ")
}

/// A distance the engine wrote as an `f32`, rounded to whole feet.
pub(crate) fn feet(distance: f32) -> i64 {
    f64::round(f64::from(distance)) as i64
}

/// TS `padEnd`: spaces up to `width` UTF-16 units.
pub(crate) fn pad_end(s: &str, width: usize) -> String {
    let len = s.encode_utf16().count();
    format!("{s}{}", " ".repeat(width.saturating_sub(len)))
}

/// A signed bonus: `+3`, `-1`, `+0`.
pub(crate) fn signed(n: i64) -> String {
    if n < 0 {
        n.to_string()
    } else {
        format!("+{n}")
    }
}

/// The options as an agent reads them: one line per option (id, name, cost, and its targets
/// with distance and reach); in a fight, what is left of the turn first. With `described`, an
/// option's `summary` (the rule's own text from the engine) follows its line the first time its
/// action shows up, and the action joins the set: the agent's session keeps what it read, so later
/// listings stay short. Without it, no summaries (TS `formatOptions`). `actor` is whose options
/// they are.
pub fn format_options(
    actor: &Handle,
    options: &[ActionOption],
    budget: Option<&TurnBudget>,
    can_end_turn: bool,
    mut described: Option<&mut HashSet<String>>,
) -> String {
    let mut lines: Vec<String> = options
        .iter()
        .map(|option| {
            let line = format_option(actor, option);
            let summary = option.summary.as_deref().filter(|s| !s.is_empty());
            match (described.as_deref_mut(), summary) {
                (Some(seen), Some(summary)) if !seen.contains(&option.action) => {
                    seen.insert(option.action.clone());
                    format!("{line}\n  {summary}")
                }
                _ => line,
            }
        })
        .collect();
    if let Some(budget) = budget {
        lines.insert(0, format!("Left this turn: {}", format_budget(budget)));
    }
    if can_end_turn {
        lines.push("- end_turn: end your turn".into());
    }
    lines.join("\n")
}

/// What is left of a turn: "Action used · Bonus Action free · Reaction free · 4 of 60 ft left".
fn format_budget(budget: &TurnBudget) -> String {
    let used = |name: &str, n: u8| match n {
        0 => format!("{name} used"),
        1 => format!("{name} free"),
        n => format!("{name} {n} left"),
    };
    [
        used("Action", budget.action),
        used("Bonus Action", budget.bonus_action),
        used("Reaction", budget.reaction),
        format!("{} of {} ft left", budget.movement_ft, budget.speed_ft),
    ]
    .join(" · ")
}

fn format_option(actor: &Handle, option: &ActionOption) -> String {
    // The cost's fields in the order the engine writes them, as `Object.entries` reads them.
    let c = &option.cost;
    let cost: Vec<String> = [
        ("action", u32::from(c.action)),
        ("bonus_action", u32::from(c.bonus_action)),
        ("reaction", u32::from(c.reaction)),
        ("movement_ft", c.movement_ft),
        ("spell_slot", c.spell_slot.map_or(0, u32::from)),
    ]
    .into_iter()
    .filter(|(_, n)| *n > 0)
    .map(|(key, n)| {
        if key == "movement_ft" {
            format!("{n} ft")
        } else {
            key.replacen('_', " ", 1)
        }
    })
    .chain(c.pool.iter().map(|pool| {
        let own = pool.id.rsplit('.').next().unwrap_or(&pool.id);
        format!("{}: {}", own.replace('_', " "), pool.amount)
    }))
    .collect();
    let cost = if cost.is_empty() {
        String::new()
    } else {
        format!(" ({})", cost.join(", "))
    };
    let mut parts = vec![format!("- {}: {}{cost}", option.option_id.0, option.name)];
    let area = option
        .area
        .as_ref()
        .filter(|_| option.targeting == Targeting::Area);
    if let Some(area) = area {
        parts.push(format!(
            "area {} {} ft; aim at a creature or anchor",
            wire(&area.shape),
            area.size_ft
        ));
    } else if option.targeting == Targeting::Point {
        parts.push(format_spots(&option.spots));
    } else if !option.targets.is_empty() {
        let most = if option.max_targets > 1 {
            format!("up to {}: ", option.max_targets)
        } else {
            String::new()
        };
        let targets: Vec<String> = option
            .targets
            .iter()
            .map(|t| {
                let walks = if t.in_range { "" } else { " (walks first)" };
                // Two creatures can stand in one place, so the feet don't tell who it is.
                if t.handle == *actor {
                    return format!("{} (self)", t.handle.0);
                }
                format!("{} {} ft{walks}", t.handle.0, feet(t.distance_ft))
            })
            .collect();
        parts.push(format!("targets {most}{}", targets.join(", ")));
    } else if !option.items.is_empty() {
        // `pick_up` aims at an item on the ground, not a creature (protocol §4.19).
        let items: Vec<String> = option
            .items
            .iter()
            .map(|i| {
                let walks = if i.in_range { "" } else { " (walks first)" };
                format!(
                    "{} ({}) {} ft{walks}",
                    i.handle.0,
                    i.name,
                    feet(i.distance_ft)
                )
            })
            .collect();
        parts.push(format!("items {}", items.join(", ")));
    }
    if !option.variants.is_empty() {
        let variants: Vec<&str> = option.variants.iter().map(|v| v.variant.as_str()).collect();
        parts.push(format!("variant one of {}", variants.join(", ")));
    }
    parts.join("; ")
}

/// The free spaces an option can go to (protocol §4.4), as a tool names them.
fn format_spots(spots: &[Spot]) -> String {
    if spots.is_empty() {
        return "goes to one free space, and there is none to name now".to_owned();
    }
    let spots: Vec<String> = spots
        .iter()
        .map(|spot| {
            let to = match &spot.aim {
                Aim::Away => "aim_place away (far from the other side)".to_owned(),
                Aim::Creature { handle } => format!("aim_creature {}", handle.0),
                Aim::Anchor { anchor } => format!("aim_place {anchor}"),
                Aim::Point { point } => format!("({}, {})", feet(point.x_ft), feet(point.y_ft)),
            };
            format!("{to} {} ft", feet(spot.distance_ft))
        })
        .collect();
    format!("goes to one free space: {}", spots.join(", "))
}

/// What the viewer perceives: round, anchors and creatures with distance and health band (TS
/// `formatState`).
pub fn format_state(state: &State) -> String {
    let mut lines: Vec<String> = Vec::new();
    match state {
        State::Player {
            mode,
            scene_id,
            round,
            me,
            others,
            anchors,
            world,
            ..
        } => {
            lines.push(scene_line(scene_id.as_deref(), &wire(mode), *round));
            lines.push(format!(
                "You: {} ({}), {}/{} HP, {}{}.",
                me.name,
                me.handle.0,
                me.hp,
                me.hp_max,
                wire(&me.life_state),
                beasts::tail(me.form.as_ref())
            ));
            for c in others {
                lines.push(format!(
                    "- {} ({}, {}): {}{}{}{}, {} ft away",
                    c.name,
                    c.handle.0,
                    wire(&c.side),
                    wire(&c.health),
                    conditions_tail(&c.conditions),
                    seen_tail(&c.in_plain_sight),
                    beasts::tail(c.form.as_ref()),
                    feet(c.distance_ft)
                ));
            }
            if !anchors.is_empty() {
                let places: Vec<String> = anchors
                    .iter()
                    .map(|a| format!("{} ({}, {} ft)", a.name, a.id, feet(a.distance_ft)))
                    .collect();
                lines.push(format!("Places: {}.", places.join("; ")));
            }
            if let Some(world) = world {
                lines.push(String::new());
                lines.extend(world_lines(world));
            }
        }
        State::Dm {
            mode,
            scene_id,
            round,
            creatures,
            anchors,
            ..
        } => {
            lines.push(scene_line(scene_id.as_deref(), &wire(mode), *round));
            for c in creatures {
                lines.push(format!(
                    "- {} ({}, {}): {}{}{}{}",
                    c.name,
                    c.handle.0,
                    wire(&c.side),
                    wire(&c.health),
                    conditions_tail(&c.conditions),
                    seen_tail(&c.in_plain_sight),
                    beasts::tail(c.form.as_ref())
                ));
            }
            if !anchors.is_empty() {
                let places: Vec<String> = anchors
                    .iter()
                    .map(|a| format!("{} ({})", a.name, a.id))
                    .collect();
                lines.push(format!("Places: {}.", places.join("; ")));
            }
        }
    }
    lines.join("\n")
}

fn scene_line(scene: Option<&str>, mode: &str, round: Option<u32>) -> String {
    let round = round
        .filter(|r| *r > 0)
        .map_or(String::new(), |r| format!(", round {r}"));
    format!("Scene {}, {mode}{round}.", scene.unwrap_or("none"))
}

fn conditions_tail<T: Serialize>(conditions: &[T]) -> String {
    if conditions.is_empty() {
        return String::new();
    }
    let names: Vec<String> = conditions.iter().map(wire).collect();
    format!(", {}", names.join(", "))
}

/// What anyone sees on a creature (API-118, API-124), after its conditions.
fn seen_tail(seen: &[InPlainSight]) -> String {
    let words = seen.iter().map(|s| match s {
        InPlainSight::Burning => ", on fire".to_owned(),
        InPlainSight::Bound { by, with } => {
            let by = by
                .as_ref()
                .map_or(String::new(), |by| format!(" by {}", by.0));
            format!(", tied up with {}{by}", wire(with))
        }
        InPlainSight::BrokenLeg => ", with a broken leg".to_owned(),
        InPlainSight::Sick => ", ill".to_owned(),
    });
    words.collect()
}

/// Copper as coins a reader counts: 300 is "3 gp", 250 is "2 gp 5 sp", 7 is "7 cp".
fn coin_words(copper: u64) -> String {
    let parts: Vec<String> = [
        (copper / 100, "gp"),
        ((copper % 100) / 10, "sp"),
        (copper % 10, "cp"),
    ]
    .into_iter()
    .filter(|(n, _)| *n > 0)
    .map(|(n, d)| format!("{n} {d}"))
    .collect();
    if parts.is_empty() {
        "0 cp".into()
    } else {
        parts.join(" ")
    }
}

fn clock_time(clock: &ClockView) -> String {
    format!("{:02}:{:02}", clock.hour, clock.minute)
}

/// A place id with its name, "Vale Town (vale_town)", or the id alone for a place not listed.
fn namer<'a>(places: impl Iterator<Item = (&'a str, &'a str)>) -> impl Fn(&str) -> String + 'a {
    let names: HashMap<&str, &str> = places.collect();
    move |id| match names.get(id) {
        Some(name) => format!("{name} ({id})"),
        None => id.to_owned(),
    }
}

/// Every wagon's cargo, "3 salt, 2 rope", or `None` for an empty caravan.
fn cargo(caravan: &CaravanView) -> Option<String> {
    let cargo: Vec<String> = caravan
        .wagons
        .iter()
        .flat_map(|w| w.cargo.iter().map(|c| format!("{} {}", c.quantity, c.name)))
        .collect();
    (!cargo.is_empty()).then(|| cargo.join(", "))
}

/// "s" after a count other than one.
fn s(n: impl Into<u64>) -> &'static str {
    if n.into() == 1 { "" } else { "s" }
}

/// The living world as one player knows it (M9, AGT-80): the day and hour, where the caravan
/// is, the places and roads the party knows, the caravan, a road card waiting for its decision,
/// the escort contract, and the townsfolk met. Only what the player view carries (TS
/// `worldLines`).
fn world_lines(world: &WorldPlayer) -> Vec<String> {
    let named = namer(
        world
            .places
            .iter()
            .map(|p| (p.id.as_str(), p.name.as_str())),
    );
    let clock = &world.clock;
    let where_ = match &world.at {
        WorldPosition::At { place } => format!("The caravan is at {}.", named(place)),
        WorldPosition::OnRoad {
            road,
            came_from,
            miles_left,
        } => format!(
            "The caravan is on the road {road}, out from {}, {miles_left} miles from its end.",
            named(came_from)
        ),
    };
    let mut lines = vec![format!(
        "Day {}, {} ({}). {where_}",
        clock.day,
        spaced(&clock.watch),
        clock_time(clock)
    )];
    lines.push(format!(
        "Travel left today: {} miles at a fast pace, {} normal, {} slow.",
        world.today.fast, world.today.normal, world.today.slow
    ));
    if world.drives {
        lines.push("You may move the caravan on (travel) and end the day (rest_night).".into());
    }
    let places: Vec<String> = world.places.iter().map(place_words).collect();
    lines.push(format!("Known places: {}.", places.join("; ")));
    if !world.roads.is_empty() {
        let roads: Vec<String> = world
            .roads
            .iter()
            .map(|r| {
                let good = if r.good_road { " on a good road" } else { "" };
                format!(
                    "{}: {} to {}, {} miles of {}{good}, {} pace at most",
                    r.id,
                    named(&r.from),
                    named(&r.to),
                    r.miles,
                    wire(&r.terrain),
                    wire(&r.max_pace)
                )
            })
            .collect();
        lines.push(format!("Roads: {}.", roads.join("; ")));
    }
    if !world.unexplored.is_empty() {
        let roads: Vec<String> = world
            .unexplored
            .iter()
            .map(|r| format!("{} from {}, {} miles", r.id, named(&r.from), r.miles))
            .collect();
        lines.push(format!(
            "Roads to places you don't know yet: {}.",
            roads.join("; ")
        ));
    }
    let wagons = &world.caravan.wagons;
    let carrying = cargo(&world.caravan).map_or(String::new(), |c| format!(", carrying {c}"));
    lines.push(format!(
        "The caravan ({}'s): {} wagon{}{carrying}.",
        world.caravan.owner,
        wagons.len(),
        s(wagons.len() as u64)
    ));
    if let Some(card) = &world.card {
        lines.extend(card_lines(card));
    }
    if let Some(escort) = &world.escort {
        lines.push(escort_line(escort, &named(&escort.destination)));
    }
    if !world.npcs.is_empty() {
        let met: Vec<String> = world
            .npcs
            .iter()
            .map(|n| {
                let of = n
                    .place
                    .as_deref()
                    .filter(|p| !p.is_empty())
                    .map_or(String::new(), |p| format!(" of {}", named(p)));
                let dead = if n.alive { "" } else { " (dead)" };
                format!("{}{of}{dead}", n.name)
            })
            .collect();
        lines.push(format!("People you have met: {}.", met.join("; ")));
    }
    lines
}

/// A place the party knows: "Vale Town (vale_town, town, market, inn 5 SP a night each)".
fn place_words(p: &PlaceKnown) -> String {
    let market = if p.market { ", market" } else { "" };
    let inn = p.inn_cp.map_or(String::new(), |cp| {
        format!(", inn {} a night each", coin_words(cp.into()))
    });
    format!("{} ({}, {}{market}{inn})", p.name, p.id, p.kind)
}

/// The road card on the table: whose call it is, its choices, what was said and who is waited for.
fn card_lines(card: &CardPlayer) -> Vec<String> {
    let call = if card.target == CardTarget::Caravan {
        "the caravan's call"
    } else {
        "the Blades decide"
    };
    let mut lines = vec![format!("A road card waits ({call}): {}", card.text)];
    let choices: Vec<String> = card
        .choices
        .iter()
        .map(|c| format!("{}: {}", c.id, c.text))
        .collect();
    lines.push(format!("Choices: {}", choices.join(" | ")));
    if !card.said.is_empty() {
        let said: Vec<String> = card
            .said
            .iter()
            .map(|s| format!("{} {}", s.actor.0, s.choice))
            .collect();
        lines.push(format!("Said so far: {}.", said.join(", ")));
    }
    if !card.waiting_for.is_empty() {
        lines.push(format!("Waiting for: {}.", handles(&card.waiting_for)));
    }
    lines
}

/// The escort contract, and what each Blade has served and been paid.
fn escort_line(e: &EscortView, destination: &str) -> String {
    let done = if e.done { ", done" } else { "" };
    let blades: Vec<String> = e
        .blades
        .iter()
        .map(|b| {
            format!(
                "{}: {} day{} served, {} paid",
                b.handle.0,
                b.served,
                s(b.served),
                coin_words(b.paid_cp)
            )
        })
        .collect();
    format!(
        "Escort contract: to {destination} for {} a day each{done}. {}.",
        coin_words(e.wage_cp.into()),
        blades.join("; ")
    )
}

fn handles(list: &[Handle]) -> String {
    list.iter()
        .map(|h| h.0.as_str())
        .collect::<Vec<_>>()
        .join(", ")
}

/// The time of day in words, for the map and the panel: "Day 2, early morning" (TS `dayLine`).
pub fn day_line(world: &WorldPlayer) -> String {
    format!("Day {}, {}", world.clock.day, spaced(&world.clock.watch))
}

/// A place's name from the world, or its id with spaces.
fn place_name(world: &WorldPlayer, id: &str) -> String {
    world
        .places
        .iter()
        .find(|p| p.id == id)
        .map_or_else(|| id.replace('_', " "), |p| p.name.clone())
}

/// Where the caravan is, in a few words: the place's name, or the road and how far is left (TS
/// `caravanAt`).
pub fn caravan_at(world: &WorldPlayer) -> String {
    match &world.at {
        WorldPosition::At { place } => place_name(world, place),
        WorldPosition::OnRoad {
            road,
            came_from,
            miles_left,
        } => {
            let toward = world
                .roads
                .iter()
                .find(|r| &r.id == road)
                .map(|r| if &r.from == came_from { &r.to } else { &r.from });
            let end = toward.map_or(" left".to_owned(), |t| {
                format!(" to {}", place_name(world, t))
            });
            format!("{}, {miles_left} mi{end}", road.replace('_', " "))
        }
    }
}

/// Time on the move in words (AGT-83): "under half an hour", "about an hour", "about 5 hours".
/// Never minutes.
fn travel_time(minutes: u32) -> String {
    if minutes < 30 {
        return "under half an hour".into();
    }
    if minutes < 60 {
        return "under an hour".into();
    }
    let hours = f64::round(f64::from(minutes) / 60.0) as i64;
    if hours == 1 {
        "about an hour".into()
    } else {
        format!("about {hours} hours")
    }
}

/// When the caravan gets somewhere, as a watch (AGT-83): "afternoon" today, "tomorrow morning",
/// "day 5, evening".
fn arrival_words(arrives: &ClockView, today: u32) -> String {
    let watch = spaced(&arrives.watch);
    if arrives.day == today {
        watch
    } else if arrives.day == today + 1 {
        format!("tomorrow {watch}")
    } else {
        format!("day {}, {watch}", arrives.day)
    }
}

/// The form of a map sketch: `/map`'s, or the side pane's, which fits 49 columns.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MapForm {
    /// `/map`.
    #[default]
    Wide,
    /// The side pane.
    Pane,
}

/// A map row: the left part padded, then the right, or the left alone.
pub(crate) fn row(left: &str, right: &str, width: usize) -> String {
    if right.is_empty() {
        left.to_owned()
    } else {
        format!("{} {right}", pad_end(left, width))
    }
}

/// A road off the route, before the nearest-first sort.
struct Off {
    label: String,
    miles: u32,
    right: String,
}

/// What every part of a map sketch reads: the world, its form, and the way ahead.
struct Sketch<'a> {
    world: &'a WorldPlayer,
    wide: bool,
    /// Where the right half of a row starts.
    width: usize,
    /// The place the caravan is at; `None` on the road.
    here: Option<&'a str>,
    /// The legs of the route the party knows.
    legs: &'a [TripLegView],
    /// Whether they reach the destination.
    complete: bool,
}

impl<'a> Sketch<'a> {
    fn of(world: &'a WorldPlayer, form: MapForm) -> Self {
        let wide = form == MapForm::Wide;
        Self {
            world,
            wide,
            width: if wide { 26 } else { 20 },
            here: match &world.at {
                WorldPosition::At { place } => Some(place.as_str()),
                WorldPosition::OnRoad { .. } => None,
            },
            legs: world.trip.as_ref().map_or(&[][..], |t| &t.legs),
            complete: world.trip.as_ref().is_some_and(|t| t.complete),
        }
    }

    /// What a place is: its kind, and whether it has a market and an inn.
    fn about(&self, id: &str) -> String {
        let Some(p) = self.world.places.iter().find(|p| p.id == id) else {
            return String::new();
        };
        let mut parts = vec![p.kind.clone()];
        if p.market {
            parts.push("market".into());
        }
        if p.inn_cp.is_some() {
            parts.push("inn".into());
        }
        parts.join(", ")
    }

    /// A road's own words, with `miles` of it to go.
    fn road_words(&self, r: &RoadKnown, miles: u32) -> String {
        if !self.wide {
            return format!("{miles} mi");
        }
        let country = if r.good_road {
            "good road".to_owned()
        } else {
            format!("{} country", wire(&r.terrain))
        };
        format!("{} · {miles} mi · {country}", r.id.replace('_', " "))
    }

    fn leg_time(&self, minutes: u32, nights: u32) -> String {
        if nights == 0 {
            travel_time(minutes)
        } else if self.wide {
            let n = if nights == 1 {
                "one night".to_owned()
            } else {
                format!("{nights} nights")
            };
            format!("{}, {n} out", travel_time(minutes))
        } else {
            format!("{}, overnight", travel_time(minutes))
        }
    }

    /// The caravan's own row.
    fn here_row(&self) -> String {
        let Some(here) = self.here else {
            return format!("▶ on the {}", caravan_at(self.world));
        };
        let right = if self.wide {
            format!("you are here · {}", self.about(here))
        } else {
            String::new()
        };
        let name = place_name(self.world, here);
        row(&format!("▶ {name}"), &right, self.width)
    }

    /// One leg of the route: the road, then the stop it ends at.
    fn leg_rows(&self, leg: &TripLegView, last: bool) -> [String; 2] {
        let road = self.world.roads.iter().find(|r| r.id == leg.road);
        // The leg's own miles: on the road, the first leg is what is left of it, not the road's length.
        let left = road.map_or(format!("{} mi", leg.miles), |r| {
            self.road_words(r, leg.miles)
        });
        let end = if last && self.complete { "◎" } else { "●" };
        let arrive = if self.wide { "arrive " } else { "" };
        let ends = if self.wide && last && self.complete {
            " · the contract ends"
        } else {
            ""
        };
        let when = arrival_words(&leg.arrives, self.world.clock.day);
        [
            row(
                &format!("│ {left}"),
                &self.leg_time(leg.minutes, leg.nights),
                if self.wide { 38 } else { 20 },
            ),
            row(
                &format!("{end} {}", place_name(self.world, &leg.to)),
                &format!("{arrive}{when}{ends}"),
                self.width,
            ),
        ]
    }

    /// The whole way left: its miles, its time on the road and when the caravan is there.
    fn way_left(&self, last_leg: &TripLegView) -> [String; 3] {
        let (legs, today) = (self.legs, self.world.clock.day);
        let miles: u32 = legs.iter().map(|l| l.miles).sum();
        let nights: u32 = legs.iter().map(|l| l.nights).sum();
        let minutes: u32 = legs.iter().map(|l| l.minutes).sum();
        let when = if nights == 0 && last_leg.arrives.day == today {
            "there by tonight".to_owned()
        } else {
            let n = if nights == 1 {
                "a night".to_owned()
            } else {
                format!("{nights} nights")
            };
            format!(
                "{n} on the way, there {}",
                arrival_words(&last_leg.arrives, today)
            )
        };
        [
            String::new(),
            format!("{miles} mi to go · {} on the road", travel_time(minutes)),
            if self.complete {
                when
            } else {
                "the rest of the way is new to you".into()
            },
        ]
    }

    /// Off the route: every road from a place on it that the route doesn't take, as the world has
    /// them.
    fn off_route(&self) -> Vec<Off> {
        let taken: HashSet<&str> = self.legs.iter().map(|l| l.road.as_str()).collect();
        let on_route: HashSet<&str> = self
            .here
            .into_iter()
            .chain(self.legs.iter().map(|l| l.to.as_str()))
            .collect();
        let mut off: Vec<Off> = Vec::new();
        for r in &self.world.roads {
            if taken.contains(r.id.as_str()) {
                continue;
            }
            for (a, b) in [(&r.from, &r.to), (&r.to, &r.from)] {
                // A road between two stops the route doesn't take (a shortcut) shows once, from its first end.
                if !on_route.contains(a.as_str()) || (on_route.contains(b.as_str()) && a == &r.to) {
                    continue;
                }
                off.push(self.known_off(r, a, b));
            }
        }
        let unknown = self.world.unexplored.iter();
        off.extend(
            unknown
                .filter(|r| on_route.contains(r.from.as_str()))
                .map(|r| self.unknown_off(r)),
        );
        off
    }

    /// The time a road takes, when the engine worked it out.
    fn reach_time(&self, reach: Option<&ReachView>) -> String {
        reach.map_or(String::new(), |x| self.leg_time(x.minutes, x.nights))
    }

    fn known_off(&self, r: &RoadKnown, a: &str, b: &str) -> Off {
        let from = if Some(a) == self.here {
            "here".to_owned()
        } else {
            place_name(self.world, a)
        };
        let time = self.reach_time(r.reach.as_ref());
        let right = if time.is_empty() {
            format!("{} mi from {from}", r.miles)
        } else if self.wide {
            format!("{} mi from {from}   {time}", r.miles)
        } else {
            time
        };
        Off {
            label: place_name(self.world, b),
            miles: r.miles,
            right,
        }
    }

    /// An unknown road, not a place (Stas's run, 2026-11-05: "? somewhere new 4 mi from
    /// Saltmouth" read as where the party camped): the line says it is a road and where it starts.
    fn unknown_off(&self, r: &RoadUnexplored) -> Off {
        let is_here = Some(r.from.as_str()) == self.here;
        let out = if is_here {
            "here".to_owned()
        } else {
            place_name(self.world, &r.from)
        };
        let time = self.reach_time(r.reach.as_ref());
        let label = if self.wide || is_here {
            "? unknown road".into()
        } else {
            format!("? road out of {out}")
        };
        let right = match (self.wide, time.is_empty()) {
            (true, true) => format!("{} mi out of {out}", r.miles),
            (true, false) => format!("{} mi out of {out}   {time}", r.miles),
            (false, true) => format!("{} mi", r.miles),
            (false, false) => time,
        };
        Off {
            label,
            miles: r.miles,
            right,
        }
    }
}

/// `/map` and the side pane (AGT-83, B2 of the travel planner): the way ahead in travel order.
/// With an escort under way, the route from here to the destination, each next stop with its
/// rough time and the watch the caravan gets there, as the engine worked them out (`trip`,
/// `reach`; API-49); then the places off the route, nearest first, a road whose end is unknown as
/// "? unknown road". Without a route, the roads out of here, nearest first. Times are words and
/// watches only, never a clock. Only the player's own world view goes in (TS `mapLines`).
pub fn map_lines(world: &WorldPlayer, form: MapForm) -> Vec<String> {
    let map = Sketch::of(world, form);
    let mut head = vec![
        format!("Day {}", world.clock.day),
        spaced(&world.clock.watch),
    ];
    if let Some(e) = world.escort.as_ref().filter(|e| !e.done) {
        head.push(format!("to {}", place_name(world, &e.destination)));
    }
    let mut lines = vec![head.join(" · "), String::new(), map.here_row()];
    for (i, leg) in map.legs.iter().enumerate() {
        lines.extend(map.leg_rows(leg, i == map.legs.len() - 1));
    }
    if world.trip.is_some() && !map.complete {
        lines.push("│ … then on, by roads you don't know yet".into());
    }
    if map.wide
        && let Some(last_leg) = map.legs.last()
    {
        lines.extend(map.way_left(last_leg));
    }
    let mut off = map.off_route();
    if !off.is_empty() {
        lines.push(String::new());
        lines.push(
            match (map.legs.is_empty(), map.wide) {
                (false, true) => "OFF THE ROUTE",
                (false, false) => "off the route",
                (true, true) => "ROADS FROM HERE",
                (true, false) => "roads from here",
            }
            .into(),
        );
        // Nearest first.
        off.sort_by_key(|o| o.miles);
        for o in off {
            lines.push(row(&format!("  {}", o.label), &o.right, map.width));
        }
    }
    lines
}

// DEPRECATED(CON-87): drop with `format_sheet`: the sheet as the seat's text; the app draws the
// sheet (N22 dropped by Stas, 2026-12-11).
/// How a pool comes back, in words.
fn recharge(r: &nat20_api_contract::Recharge) -> String {
    match wire(r).as_str() {
        "turn" => "each turn".into(),
        "short_rest" => "short rest".into(),
        "long_rest" => "long rest".into(),
        "never" => "doesn't recharge".into(),
        other => other.into(),
    }
}

/// The human's own sheet for `/sheet` (owner view), as lines a first-time player can read (scope
/// §6.6). It says "Armor Class" and "save difficulty" in words: the leak scan reads "AC 15" and
/// "DC 12" in the human's stream as a leaked target number, whoever's it is. AI players read the
/// sheet as JSON through `my_sheet` (TS `formatSheet`).
pub fn format_sheet(sheet: &Sheet) -> String {
    let who = match sheet.level.filter(|l| *l > 0) {
        Some(level) => str::trim(&format!(
            "level {level} {} {}",
            sheet.species,
            sheet.class.as_deref().unwrap_or("")
        ))
        .to_owned(),
        None => sheet.species.clone(),
    };
    let subclass = sheet
        .subclass
        .as_deref()
        .filter(|s| !s.is_empty())
        .map_or(String::new(), |s| format!(" ({})", titled(s)));
    let temp = if sheet.temp_hp > 0 {
        format!(", plus {} temporary", sheet.temp_hp)
    } else {
        String::new()
    };
    let mut lines = vec![
        format!("{}, {who}{subclass}", sheet.name),
        format!(
            "Hit Points {} of {}{temp} · Armor Class {} · Speed {} ft · Initiative {} · Proficiency Bonus {} · Passive Perception {}",
            sheet.hp,
            sheet.hp_max,
            sheet.ac,
            sheet.speed_ft,
            signed(sheet.initiative_bonus.into()),
            signed(sheet.proficiency_bonus.into()),
            sheet.passive_perception
        ),
    ];
    // Experience (AGT-80): whether the next level is due, which the road's level_up tool needs.
    if let Some(xp) = &sheet.xp {
        lines.push(if xp.can_level_up {
            format!(
                "Experience: {} XP. You can level up now: out of a fight, call level_up.",
                xp.points
            )
        } else {
            let next = xp
                .next_level
                .map_or(String::new(), |n| format!(", the next level at {n}"));
            format!("Experience: {} XP{next}.", xp.points)
        });
    }
    // The purse (B4): the coins themselves, as the character holds them.
    let c = &sheet.purse.coins;
    let coins: Vec<String> = [
        (c.pp, "platinum"),
        (c.gp, "gold"),
        (c.ep, "electrum"),
        (c.sp, "silver"),
        (c.cp, "copper"),
    ]
    .into_iter()
    .filter(|(n, _)| *n > 0)
    .map(|(n, metal)| format!("{n} {metal}"))
    .collect();
    lines.push(if coins.is_empty() {
        "Purse: empty.".into()
    } else {
        format!("Purse: {}.", coins.join(", "))
    });
    if sheet.life_state != LifeState::Conscious {
        lines.push(format!(
            "You are {}. Death saving throws: {} successes, {} failures.",
            wire(&sheet.life_state),
            sheet.death_saves.successes,
            sheet.death_saves.failures
        ));
    }
    if let Some(form) = &sheet.form {
        lines.push(beasts::sheet_line(form, nat20_seat_contract::Language::En));
    }
    let status = status_words(sheet);
    if !status.is_empty() {
        lines.push(status.join(" · "));
    }
    lines.extend(revealed_lines::sheet_lines(
        &sheet.revealed,
        titled,
        nat20_seat_contract::Language::En,
    ));
    lines.extend(skill_lines(sheet));
    lines.extend(spell_lines(sheet));
    lines.extend(kit_lines(sheet));
    lines.join("\n")
}

/// What holds the character now: conditions, exhaustion, concentration and effects.
fn status_words(sheet: &Sheet) -> Vec<String> {
    let mut status: Vec<String> = Vec::new();
    if !sheet.conditions.is_empty() {
        let names: Vec<String> = sheet.conditions.iter().map(wire).collect();
        status.push(format!("Conditions: {}", names.join(", ")));
    }
    if sheet.exhaustion > 0 {
        status.push(format!("Exhaustion level {}", sheet.exhaustion));
    }
    if let Some(c) = &sheet.concentration {
        status.push(format!("Concentrating on {}", c.spell));
    }
    if !sheet.effects.is_empty() {
        let effects: Vec<String> = sheet
            .effects
            .iter()
            .map(|e| format!("{} (from {})", e.name, e.source.0))
            .collect();
        status.push(format!("Effects: {}", effects.join(", ")));
    }
    status
}

/// The abilities, then the skills, the trained ones apart.
fn skill_lines(sheet: &Sheet) -> Vec<String> {
    let abilities: Vec<String> = sheet
        .abilities
        .iter()
        .map(|a| {
            let short: String = wire(&a.ability).chars().take(3).collect();
            let proficient = if a.save_proficient {
                ", proficient"
            } else {
                ""
            };
            format!(
                "{} {} ({}; save {}{proficient})",
                short.to_uppercase(),
                a.score,
                signed(a.modifier.into()),
                signed(a.save_bonus.into())
            )
        })
        .collect();
    let mut lines = vec![format!("Abilities: {}", abilities.join(" · "))];
    let skill = |s: &SkillLine| {
        let expertise = if s.proficiency == ProficiencyLevel::Expertise {
            " (expertise)"
        } else {
            ""
        };
        format!(
            "{} {}{expertise}",
            titled(&wire(&s.skill)),
            signed(s.bonus.into())
        )
    };
    let trained: Vec<String> = sheet
        .skills
        .iter()
        .filter(|s| s.proficiency != ProficiencyLevel::None)
        .map(skill)
        .collect();
    if !trained.is_empty() {
        lines.push(format!("Skills you are trained in: {}", trained.join(", ")));
    }
    let other: Vec<String> = sheet
        .skills
        .iter()
        .filter(|s| s.proficiency == ProficiencyLevel::None)
        .map(skill)
        .collect();
    lines.push(format!("Other skills: {}", other.join(", ")));
    lines
}

/// Spellcasting: the numbers, the slots and the spells.
fn spell_lines(sheet: &Sheet) -> Vec<String> {
    let mut lines = Vec::new();
    for line in &sheet.spellcasting {
        lines.push(format!(
            "Spellcasting ({}, {}): spell attack {}, spell save difficulty {}",
            titled(&line.class),
            titled(&wire(&line.ability)),
            signed(line.attack_bonus.into()),
            line.save_dc
        ));
    }
    if !sheet.spell_slots.is_empty() {
        let slots: Vec<String> = sheet
            .spell_slots
            .iter()
            .map(|s| format!("level {}: {} of {}", s.level, s.remaining, s.max))
            .collect();
        lines.push(format!("Spell slots: {}", slots.join(", ")));
    }
    let cantrips: Vec<&str> = sheet
        .spells
        .iter()
        .filter(|s| s.level == 0)
        .map(|s| s.name.as_str())
        .collect();
    let levelled: Vec<String> = sheet
        .spells
        .iter()
        .filter(|s| s.level > 0)
        .map(|s| {
            let concentration = if s.concentration {
                ", concentration"
            } else {
                ""
            };
            let ready = if s.prepared {
                ""
            } else {
                ", in your spellbook, not ready"
            };
            format!("{} (level {}{concentration}{ready})", s.name, s.level)
        })
        .collect();
    if !cantrips.is_empty() {
        lines.push(format!("Cantrips: {}", cantrips.join(", ")));
    }
    if !levelled.is_empty() {
        lines.push(format!("Spells: {}", levelled.join(", ")));
    }
    // The morning's change (API-111), which the prepare_spells tool needs.
    if sheet.can_change_spells {
        lines.push(
            "This morning you can change the spells you have ready: call prepare_spells before the party travels or fights.".into(),
        );
    }
    lines
}

/// Limited uses, Hit Point Dice, equipment and features.
fn kit_lines(sheet: &Sheet) -> Vec<String> {
    let mut lines = Vec::new();
    if !sheet.resources.is_empty() {
        let uses: Vec<String> = sheet
            .resources
            .iter()
            .map(|r| {
                let regain = r
                    .short_rest_regain
                    .filter(|n| *n > 0)
                    .map_or(String::new(), |n| format!("; a short rest gives back {n}"));
                format!(
                    "{} {} of {} ({}{regain})",
                    r.name,
                    r.remaining,
                    r.max,
                    recharge(&r.recharge)
                )
            })
            .collect();
        lines.push(format!("Limited uses: {}", uses.join(", ")));
    }
    if !sheet.hit_dice.is_empty() {
        let dice: Vec<String> = sheet
            .hit_dice
            .iter()
            .map(|d| format!("d{} {} of {}", d.die, d.remaining, d.max))
            .collect();
        lines.push(format!("Hit Point Dice: {}", dice.join(", ")));
    }
    if !sheet.equipment.is_empty() {
        let items: Vec<String> = sheet.equipment.iter().map(thing_words).collect();
        lines.push(format!("Equipment: {}", items.join(", ")));
    }
    if !sheet.features.is_empty() {
        let features: Vec<&str> = sheet.features.iter().map(|f| f.name.as_str()).collect();
        lines.push(format!("Features: {}", features.join(", ")));
    }
    lines
}

/// One thing carried: how many, and whether it is worn, attuned and charged.
fn thing_words(i: &ItemLine) -> String {
    let many = if i.quantity > 1 {
        format!(" x{}", i.quantity)
    } else {
        String::new()
    };
    let mut notes: Vec<String> = Vec::new();
    if i.equipped {
        notes.push("equipped".into());
    }
    match i.attunement {
        Some(Attunement::Needed) => notes.push("needs attunement".into()),
        Some(Attunement::Pending) => {
            notes.push("attuned at the next Short Rest".into());
        }
        Some(Attunement::Attuned) => notes.push("attuned".into()),
        None => {}
    }
    if let Some(charges) = i.charges {
        notes.push(format!("{} of {} charges", charges.left, charges.max));
    }
    let notes = if notes.is_empty() {
        String::new()
    } else {
        format!(" ({})", notes.join(", "))
    };
    format!("{}{many}{notes}", i.name)
}

/// The DM's view: every creature with its numbers, the scene's checks, encounters, spawns,
/// flags; a player view is formatted as [`format_state`] does (TS `formatDmState`).
pub fn format_dm_state(state: &State) -> String {
    let State::Dm {
        mode,
        scene_id,
        round,
        initiative,
        creatures,
        anchors,
        flags,
        checks,
        encounters,
        spawns,
        world,
        site_deeds,
        ground_items,
        marks,
        unplaced_illusions,
        ..
    } = state
    else {
        return format_state(state);
    };
    let at = |x: f32, y: f32| format!("({}, {})", feet(x), feet(y));
    let mut lines = vec![scene_line(scene_id.as_deref(), &wire(mode), *round)];
    if !initiative.is_empty() {
        lines.push(format!("Initiative: {}.", handles(initiative)));
    }
    for c in creatures {
        lines.push(format!(
            "- {} ({}, {}): {}/{} HP, AC {}, {}{}{}{}, at {}",
            c.name,
            c.handle.0,
            wire(&c.side),
            c.hp,
            c.hp_max,
            c.ac,
            wire(&c.life_state),
            conditions_tail(&c.conditions),
            seen_tail(&c.in_plain_sight),
            beasts::tail(c.form.as_ref()),
            at(c.position_ft.x_ft, c.position_ft.y_ft)
        ));
    }
    if !anchors.is_empty() {
        let list: Vec<String> = anchors
            .iter()
            .map(|a| {
                format!(
                    "{} \"{}\" {}",
                    a.id,
                    a.name,
                    at(a.position_ft.x_ft, a.position_ft.y_ft)
                )
            })
            .collect();
        lines.push(format!("Anchors: {}.", list.join("; ")));
    }
    // What lies on the ground, by the handle `pick_up` takes (§4.19).
    if !ground_items.is_empty() {
        let list: Vec<String> = ground_items
            .iter()
            .map(|g| {
                format!(
                    "{} ({}) {}",
                    g.handle.0,
                    g.name,
                    at(g.position_ft.x_ft, g.position_ft.y_ft)
                )
            })
            .collect();
        lines.push(format!("On the ground: {}.", list.join("; ")));
    }
    lines.extend(mark_lines(marks, unplaced_illusions));
    lines.extend(scene_rules(checks, encounters, spawns, flags));
    if let Some(world) = world {
        let placed: Vec<&str> = creatures.iter().map(|c| c.handle.0.as_str()).collect();
        lines.extend(dm_world_lines(world, &placed));
    }
    lines.extend(deeds_line(site_deeds));
    lines.join("\n")
}

/// What the world remembers, as one line of data for the DM: each deed, who did it and the
/// day. None when it remembers nothing.
pub fn deeds_line(deeds: &[DeedDm]) -> Option<String> {
    if deeds.is_empty() {
        return None;
    }
    let deeds: Vec<String> = deeds
        .iter()
        .map(|d| {
            let by = if d.by.is_empty() {
                "nobody".to_owned()
            } else {
                handles(&d.by)
            };
            format!("{} (by {by}, day {})", d.deed, d.day)
        })
        .collect();
    Some(format!("Deeds the world remembers: {}.", deeds.join("; ")))
}

/// The told illusions of the scene for the DM: where each is and who notices it, by the handle
/// `move` and `notice_mark` take, and those with no place yet (AGT-209).
fn mark_lines(marks: &[MarkView], unplaced: &[UnplacedIllusion]) -> Vec<String> {
    let mut lines = Vec::new();
    if !marks.is_empty() {
        let list: Vec<String> = marks
            .iter()
            .map(|m| {
                let noticed = if m.noticed.is_empty() {
                    "nobody notices it".to_owned()
                } else {
                    format!("noticed by {}", handles(&m.noticed))
                };
                format!(
                    "{} \"{}\" ({}, {}'s) ({}, {}), {noticed}",
                    m.handle.0,
                    m.name,
                    wire(&m.kind),
                    m.by.0,
                    feet(m.position_ft.x_ft),
                    feet(m.position_ft.y_ft)
                )
            })
            .collect();
        lines.push(format!("Marks: {}.", list.join("; ")));
    }
    if !unplaced.is_empty() {
        let list: Vec<String> = unplaced
            .iter()
            .map(|u| format!("{}'s {} (within {} ft)", u.by.0, u.name, u.within_ft))
            .collect();
        lines.push(format!("Without a place yet: {}.", list.join("; ")));
    }
    lines
}

/// What the scene can do: its checks, encounters and spawns, and the flags set.
fn scene_rules(
    checks: &[CheckView],
    encounters: &[EncounterView],
    spawns: &[SpawnView],
    flags: &[String],
) -> Vec<String> {
    let mut lines = Vec::new();
    if !checks.is_empty() {
        let list: Vec<String> = checks
            .iter()
            .map(|c| {
                let test = match &c.test {
                    CheckTest::Skill { skill } => wire(skill),
                    CheckTest::Save { ability } => wire(ability),
                };
                let rolled = if c.rolled { ", rolled" } else { "" };
                format!("{} ({test} DC {}{rolled})", c.id, c.dc)
            })
            .collect();
        lines.push(format!("Checks: {}.", list.join("; ")));
    }
    if !encounters.is_empty() {
        let list: Vec<String> = encounters
            .iter()
            .map(|e| {
                let running = if e.running { " (running)" } else { "" };
                let surrender = if e.surrender_available {
                    format!(" (surrender available: {})", handles(&e.surrendering))
                } else {
                    String::new()
                };
                let runs = if e.running_away.is_empty() {
                    String::new()
                } else {
                    format!(
                        " (running away on their next turn: {})",
                        handles(&e.running_away)
                    )
                };
                let truce = if e.truce_available {
                    " (truce available)"
                } else {
                    ""
                };
                format!("{}{running}{surrender}{runs}{truce}", e.id)
            })
            .collect();
        lines.push(format!("Encounters: {}.", list.join("; ")));
    }
    if !spawns.is_empty() {
        let list: Vec<String> = spawns
            .iter()
            .map(|s| {
                let when = serde_json::to_value(&s.when)
                    .ok()
                    .and_then(|v| v.get("kind").and_then(|k| k.as_str()).map(str::to_owned))
                    .unwrap_or_default();
                let placed = if s.placed { ", placed" } else { "" };
                format!("{} ({when}{placed})", s.id)
            })
            .collect();
        lines.push(format!("Spawns: {}.", list.join("; ")));
    }
    if !flags.is_empty() {
        lines.push(format!("Flags: {}.", flags.join(", ")));
    }
    lines
}

/// The world as the DM reads it (AGT-80): the player's lines plus the card's id and zone, the
/// route, the merchant's purse and every place NPC, with the notes of those the party can meet
/// now. `placed` are the handles in the scene; a person stands under their own id.
pub fn dm_world_lines(world: &WorldDm, placed: &[&str]) -> Vec<String> {
    let named = namer(
        world
            .places
            .iter()
            .map(|p| (p.id.as_str(), p.name.as_str())),
    );
    let clock = &world.clock;
    let where_ = match &world.at {
        WorldPosition::At { place } => format!("at {}", named(place)),
        WorldPosition::OnRoad {
            road,
            came_from,
            miles_left,
        } => format!(
            "on the road {road} out from {}, {miles_left} miles from its end",
            named(came_from)
        ),
    };
    let mut lines = vec![format!(
        "World: day {}, {} ({}); the caravan is {where_}.",
        clock.day,
        spaced(&clock.watch),
        clock_time(clock)
    )];
    let places: Vec<String> = world
        .places
        .iter()
        .map(|p| {
            let undiscovered = if p.discovered { "" } else { ", undiscovered" };
            format!(
                "{} ({}, {}, scene {}{undiscovered})",
                p.name, p.id, p.kind, p.scene
            )
        })
        .collect();
    lines.push(format!("Places: {}.", places.join("; ")));
    if !world.route.is_empty() {
        let route: Vec<String> = world.route.iter().map(|id| named(id)).collect();
        lines.push(format!("The merchant's route: {}.", route.join(", ")));
    }
    let wagons = &world.caravan.wagons;
    let carrying = cargo(&world.caravan).map_or(String::new(), |c| format!(", {c}"));
    lines.push(format!(
        "Caravan ({}): {} wagon{}{carrying}.",
        world.caravan.owner,
        wagons.len(),
        s(wagons.len() as u64)
    ));
    if let Some(card) = &world.card {
        lines.push(dm_card_line(card));
    }
    // The cards a draw offered for the DM's pick (API-53, AGT-88), and what the world remembers.
    for (i, c) in world.offered.iter().enumerate() {
        lines.push(offered_line(c, i + 1));
    }
    lines.extend(deeds_line(&world.deeds));
    if let Some(e) = &world.escort {
        let done = if e.contract.done { ", done" } else { "" };
        lines.push(format!(
            "Escort to {}{done}; the merchant's purse holds {}.",
            named(&e.contract.destination),
            coin_words(e.purse_cp)
        ));
    }
    let here = match &world.at {
        WorldPosition::At { place } => Some(place.as_str()),
        WorldPosition::OnRoad { .. } => None,
    };
    let near = |n: &NpcDm| {
        let home = n.place.as_deref().filter(|p| !p.is_empty());
        home.is_none() || home == here || placed.contains(&n.id.as_str()) || rides_or_cast(world, n)
    };
    lines.extend(npc_lines(&world.npcs, &world.deeds, &near, &named));
    lines
}

/// Whether a person is with the party away from their home: they own the caravan, or stand in the
/// cast of the card on the table or of one offered for the DM's pick (API-58).
fn rides_or_cast(world: &WorldDm, n: &NpcDm) -> bool {
    let owns = world.caravan.owner.strip_prefix("npc:") == Some(n.id.as_str());
    let on_table = world.card.iter().flat_map(|c| &c.cast);
    let offered = world.offered.iter().flat_map(|c| &c.cast);
    owns || on_table.chain(offered).any(|who| *who == n.id)
}

/// The road card on the table, with its id, zone and what each choice keeps or breaks.
fn dm_card_line(c: &CardDm) -> String {
    let choices: Vec<String> = c
        .choices
        .iter()
        .map(|x| format!("{}: {}{}", x.id, x.text, customs_tag(&x.keeps, &x.breaks)))
        .collect();
    let waiting = if c.waiting_for.is_empty() {
        String::new()
    } else {
        format!(" Waiting for {}.", handles(&c.waiting_for))
    };
    format!(
        "Road card {} ({}, {}): {} Choices: {}.{waiting}",
        c.id,
        c.zone,
        wire(&c.target),
        c.text,
        choices.join(" | ")
    )
}

/// Every place NPC, then who each one is, from the world file: the DM plays them from these notes.
/// Somebody who is not `near` the party is named without the notes, which the DM gets when they
/// meet: every state would carry the whole valley's. What a person remembers of the party (rule
/// N6) stands beside their notes, as their player reads it.
fn npc_lines(
    npcs: &[NpcDm],
    deeds: &[DeedDm],
    near: &impl Fn(&NpcDm) -> bool,
    named: &impl Fn(&str) -> String,
) -> Vec<String> {
    if npcs.is_empty() {
        return Vec::new();
    }
    let list: Vec<String> = npcs
        .iter()
        .map(|n| {
            let of = n
                .place
                .as_deref()
                .filter(|p| !p.is_empty())
                .map_or(String::new(), |p| format!(" of {}", named(p)));
            let dead = if n.alive { "" } else { ", dead" };
            let met = if n.met { ", met" } else { "" };
            format!(
                "{} ({}, {}, {}){of}{dead}{met}",
                n.name,
                n.id,
                n.monster,
                wire(&n.attitude)
            )
        })
        .collect();
    let mut lines = vec![format!("Place NPCs: {}.", list.join("; "))];
    for n in npcs.iter().filter(|n| near(n)) {
        if let Some(notes) = n.notes.as_deref().filter(|s| !s.is_empty()) {
            lines.push(format!("{} ({}): {notes}", n.name, n.id));
        }
        lines.extend(remembers_line(n, deeds));
    }
    lines
}

/// What a living person remembers of the party: a line for each deed they saw or were told of.
fn remembers_line(n: &NpcDm, deeds: &[DeedDm]) -> Option<String> {
    let line = |r: &NpcRemembers| {
        let saw = |d: &&DeedDm| d.deed == r.deed && d.saw.contains(&n.id);
        let deed = deeds.iter().find(saw)?;
        Some(format!("{} (by {})", r.company, handles(&deed.by)))
    };
    let lines: Vec<String> = n.remembers.iter().filter_map(line).collect();
    (n.alive && !lines.is_empty())
        .then(|| format!("{} remembers of the party: {}", n.id, lines.join(" ")))
}

/// The creature a reaction answers, from the engine's trigger sentence ("bren may react to
/// torva."): TS `/may react to ([\w-]+)\.$/m`, its `\w` ASCII and its `$` before any line end.
pub fn reacting_to(summary: &str) -> Option<Handle> {
    static REACTS: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"may react to ([A-Za-z0-9_-]+)\.(?:[\n\r\u{2028}\u{2029}]|\z)")
            .expect("compiles")
    });
    REACTS
        .captures(summary)
        .and_then(|c| c.get(1))
        .map(|m| Handle(m.as_str().to_owned()))
}

/// Each creature's deaths and every scene load, by `seq`, as the table has read them so far. A
/// creature is dead from its death until the next scene load, which may place a new creature
/// under the same handle (TS `Deaths`; `Default` is TS `noDeaths`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Deaths {
    died: HashMap<Handle, Vec<u64>>,
    loads: Vec<u64>,
}

/// Events a seat is told about. The session's own start line is bookkeeping, not fiction, and so
/// is the empty turn the engine still gives a dead creature that keeps its place in the
/// initiative order, and the conditions its death took off it: "comes to" under "dies" read as if
/// it had woken (a game of 2027-01-01). The deaths and scene loads in `events` are added to
/// `deaths`, so one record serves every reader, in any order (TS `tellable`).
pub fn tellable<'a>(events: &'a [Event], deaths: &mut Deaths) -> Vec<&'a Event> {
    fn note(list: &mut Vec<u64>, seq: u64) {
        if !list.contains(&seq) {
            list.push(seq);
        }
    }
    for e in events {
        match &e.kind {
            EventKind::LifeState { target, state } if *state == LifeState::Dead => {
                note(deaths.died.entry(target.clone()).or_default(), e.seq);
            }
            EventKind::SceneLoaded { .. } => note(&mut deaths.loads, e.seq),
            _ => {}
        }
    }
    let dead = |handle: &Handle, seq: u64| {
        let Some(died) = deaths
            .died
            .get(handle)
            .and_then(|list| list.iter().copied().filter(|d| *d < seq).max())
        else {
            return false;
        };
        !deaths.loads.iter().any(|l| *l > died && *l < seq)
    };
    events
        .iter()
        .filter(|e| match &e.kind {
            EventKind::SessionStarted { .. } => false,
            EventKind::TurnStart { actor } | EventKind::TurnEnd { actor } => !dead(actor, e.seq),
            EventKind::ConditionRemoved { target, .. } => !dead(target, e.seq),
            _ => true,
        })
        .collect()
}

// DEPRECATED(AGT-164): replace with `offered_line`: the Narrator's pick among drawn scenes (0089)
// reads scenes, not cards (F11; decision 0124).
/// The customs a choice keeps or breaks, for the DM (API-55): " (keeps word_kept; breaks
/// debt_paid)", or nothing (TS `customsTag`).
pub fn customs_tag(keeps: &[String], breaks: &[String]) -> String {
    let mut parts = Vec::new();
    if !keeps.is_empty() {
        parts.push(format!("keeps {}", keeps.join(", ")));
    }
    if !breaks.is_empty() {
        parts.push(format!("breaks {}", breaks.join(", ")));
    }
    if parts.is_empty() {
        String::new()
    } else {
        format!(" ({})", parts.join("; "))
    }
}

/// One card a draw offered, for the DM's pick (AGT-88): its place in the roll order, id, words,
/// choices and note (TS `offeredLine`).
pub fn offered_line(c: &nat20_api_contract::OfferedCard, n: usize) -> String {
    // The deeds it reads (AGT-91): the pick rule's first test, so the DM sees it, not guesses it.
    let reads: Vec<String> = c
        .reads
        .iter()
        .map(|d| format!("{} (contract {}, day {})", d.deed, d.contract, d.day))
        .collect();
    let choices: Vec<String> = c
        .choices
        .iter()
        .map(|x| format!("{}: {}{}", x.id, x.text, customs_tag(&x.keeps, &x.breaks)))
        .collect();
    let reads = if reads.is_empty() {
        String::new()
    } else {
        format!(" Reads: {}.", reads.join(", "))
    };
    let note = c
        .note
        .as_deref()
        .filter(|s| !s.is_empty())
        .map_or(String::new(), |note| format!(" Note: {note}"));
    format!(
        "Offered card {n}: {} ({}, {}): {} Choices: {}.{reads}{note}",
        c.id,
        c.zone,
        wire(&c.target),
        c.text,
        choices.join(" | ")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What a death takes off the dead is not told: «приходит в себя» right under «гибнет» read as
    /// if the goblin had woken. A living creature that comes to is told, and so is a new one under
    /// the same handle in the next scene.
    #[test]
    fn the_dead_do_not_come_to() {
        let events: Vec<Event> = serde_json::from_value(serde_json::json!([
            {"seq": 1, "visibility": {"scope": "public"}, "text": "", "kind": "condition_removed", "target": "goblin_4", "condition": "prone"},
            {"seq": 2, "visibility": {"scope": "public"}, "text": "", "kind": "life_state", "target": "goblin_4", "state": "dead"},
            {"seq": 3, "visibility": {"scope": "public"}, "text": "", "kind": "condition_removed", "target": "goblin_4", "condition": "incapacitated"},
            {"seq": 4, "visibility": {"scope": "public"}, "text": "", "kind": "condition_removed", "target": "goblin_4", "condition": "unconscious"},
            {"seq": 5, "visibility": {"scope": "public"}, "text": "", "kind": "condition_removed", "target": "goblin_3", "condition": "unconscious"},
            {"seq": 6, "visibility": {"scope": "public"}, "text": "", "kind": "scene_loaded", "scene_id": "s6_wrap_up", "mode": "explore"},
            {"seq": 7, "visibility": {"scope": "public"}, "text": "", "kind": "condition_removed", "target": "goblin_4", "condition": "prone"},
        ]))
        .expect("events");
        let told: Vec<u64> = tellable(&events, &mut Deaths::default())
            .iter()
            .map(|e| e.seq)
            .collect();
        assert_eq!(told, [1, 2, 5, 6, 7]);
    }

    /// The notes of who the party can meet now are the DM's: they live here or nowhere, stand in
    /// the scene, own the caravan or are in the cast of a card. Anybody else is a name.
    #[test]
    fn the_notes_of_a_person_who_is_elsewhere_wait_for_the_meeting() {
        let person = |id: &str, place: Option<&str>| {
            serde_json::json!({
                "id": id, "name": id, "monster": "commoner", "attitude": "friendly",
                "alive": true, "met": false, "place": place, "notes": format!("{id}'s notes"),
            })
        };
        let card = |cast: &[&str]| {
            serde_json::json!({
                "id": "a_card", "zone": "track", "target": "blades", "text": "A card.",
                "choices": [], "said": [], "waiting_for": [], "cast": cast,
            })
        };
        let world = |owner: &str, cast: &[&str]| -> WorldDm {
            serde_json::from_value(serde_json::json!({
                "clock": {"day": 1, "hour": 9, "minute": 0, "watch": "morning"},
                "at": {"kind": "at", "place": "wendford"},
                "today": {"fast": 0, "normal": 0, "slow": 0},
                "places": [], "roads": [], "route": [], "deeds": [], "peoples": [],
                "caravan": {"owner": owner, "wagons": []},
                "card": card(cast), "offered": [],
                "npcs": [
                    person("gwyn", Some("highsteads")),
                    person("osric", Some("wendford")),
                    person("fenn", None),
                ],
            }))
            .expect("a world")
        };
        let notes_of = |world: &WorldDm, placed: &[&str]| -> Vec<String> {
            let notes = |line: &String| line.split_once("'s notes").map(|(who, _)| who.to_owned());
            let lines = dm_world_lines(world, placed);
            lines.iter().filter_map(notes).collect()
        };
        let here = ["osric (osric): osric", "fenn (fenn): fenn"];
        let everybody = ["gwyn (gwyn): gwyn", here[0], here[1]];
        assert_eq!(notes_of(&world("bren", &["osric"]), &["bren"]), here);
        assert_eq!(notes_of(&world("bren", &["gwyn"]), &[]), everybody);
        assert_eq!(notes_of(&world("npc:gwyn", &[]), &[]), everybody);
        assert_eq!(notes_of(&world("bren", &[]), &["gwyn"]), everybody);
    }

    #[test]
    fn a_person_here_remembers_the_deeds_they_know_of() {
        let gwyn: NpcDm = serde_json::from_value(serde_json::json!({
            "id": "gwyn", "name": "Gwyn", "monster": "commoner", "attitude": "friendly",
            "alive": true, "met": true, "remembers": [
                {"deed": "fed_dog", "you": "You fed her dog.", "company": "Your company fed her dog."},
                {"deed": "sang", "you": "You sang.", "company": "Your company sang."},
            ],
        }))
        .expect("a person");
        let deed = |id: &str, saw: &[&str]| -> DeedDm {
            serde_json::from_value(serde_json::json!({
                "deed": id, "by": ["bren"], "day": 2, "contract": 1, "saw": saw,
            }))
            .expect("a deed")
        };
        let deeds = [deed("fed_dog", &["gwyn"]), deed("sang", &["tam"])];
        assert_eq!(
            remembers_line(&gwyn, &deeds).as_deref(),
            Some("gwyn remembers of the party: Your company fed her dog. (by bren)")
        );
        assert_eq!(remembers_line(&gwyn, &deeds[1..]), None);
        let dead = NpcDm {
            alive: false,
            ..gwyn
        };
        assert_eq!(remembers_line(&dead, &deeds), None);
    }

    #[test]
    fn an_option_that_goes_to_a_free_space_lists_the_spaces() {
        let mut option: ActionOption = serde_json::from_value(serde_json::json!({
            "action": "nat20_core::action.misty_step", "name": "Misty Step",
            "option_id": "cast/misty_step/2", "targeting": "point", "max_targets": 0,
            "cost": {"action": 0, "bonus_action": 1, "movement_ft": 0, "reaction": 0},
            "range_ft": 30.0, "targets": [], "variants": [],
            "spots": [
                {"aim": {"kind": "away"}, "distance_ft": 29.5,
                 "point": {"x_ft": 49.5, "y_ft": 0.0, "z_ft": 0.0}},
                {"aim": {"kind": "creature", "handle": "maren"}, "distance_ft": 15.0,
                 "point": {"x_ft": 5.0, "y_ft": 0.0, "z_ft": 0.0}},
                {"aim": {"kind": "anchor", "anchor": "post"}, "distance_ft": 5.0,
                 "point": {"x_ft": 15.0, "y_ft": 0.0, "z_ft": 0.0}}
            ]
        }))
        .expect("an option");
        assert_eq!(
            format_option(&Handle("kit".into()), &option),
            "- cast/misty_step/2: Misty Step (bonus action); goes to one free space: \
             aim_place away (far from the other side) 30 ft, aim_creature maren 15 ft, \
             aim_place post 5 ft"
        );
        option.spots.clear();
        assert_eq!(
            format_option(&Handle("kit".into()), &option),
            "- cast/misty_step/2: Misty Step (bonus action); goes to one free space, and there is \
             none to name now"
        );
    }

    /// A `pick_up` option names the items it can take, as a creature option names its targets.
    #[test]
    fn a_pick_up_option_lists_the_items_on_the_ground() {
        let recorded = include_str!("../../../contract/fixtures/ground_fight.jsonl")
            .lines()
            .map(|line| serde_json::from_str::<serde_json::Value>(line).expect("a fixture line"))
            .find(|line| line["request"]["id"] == "gf-5")
            .expect("the listing with a scimitar on the ground");
        let mut pick_up: ActionOption = serde_json::from_value(
            recorded["response"]["result"]["options"]
                .as_array()
                .expect("options")
                .iter()
                .find(|o| o["option_id"] == "pick_up")
                .expect("a pick_up option")
                .clone(),
        )
        .expect("an option");
        assert!(
            format_option(&Handle("kit".into()), &pick_up)
                .ends_with("; items scimitar_1 (Scimitar) 5 ft"),
            "{}",
            format_option(&Handle("kit".into()), &pick_up)
        );
        pick_up.items[0].in_range = false;
        assert!(format_option(&Handle("kit".into()), &pick_up).ends_with("5 ft (walks first)"));
    }
}
