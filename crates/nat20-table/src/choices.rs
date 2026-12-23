//! The human's numbered decisions (M6 spec §3.3 combat step 2, D5; TS `game/src/table/choices.ts`,
//! CON-53): every number becomes a complete command with no model call. Single-target options get
//! one line per hostile target in reach, and a follow-up pick for the rest; variants,
//! multi-target and area options open a follow-up pick from the option's own list. Built only
//! from the human's own `legal_actions` and state, both already projected for the human's viewer.

use nat20_api_contract::{
    ActionOption, Aim, CardChoiceDm, CardChoiceView, CardDm, CardPlayer, Condition,
    ConditionSource, Handle, HealthBand, ItemCandidate, LevelUpChoice, Lodging, MoveTarget, Pace,
    RejectReason, Sheet, Side, Skill, State, TargetCandidate, Targeting, TurnBudget, WorldPlayer,
    WorldPosition,
};
use nat20_seat_contract::{Choice, ChoiceAbout, ChoiceAct, ChoiceTarget, DecisionInput, Language};

use crate::seat_lines::SeatNames;
use crate::view::feet;
use crate::words::Seat;

/// How the seat words its lines (AGT-98): its strings and its names, in the run's language.
#[derive(Clone, Copy)]
pub struct SeatTalk<'a> {
    /// The seat's strings.
    pub words: Seat,
    /// The seat's names.
    pub names: &'a SeatNames,
}

/// What `legal_actions` answers, as the choices read it.
pub struct Listing<'a> {
    /// The options open now.
    pub options: &'a [ActionOption],
    /// Whether the turn may end now.
    pub can_end_turn: bool,
    /// What is left of the turn, in a fight.
    pub budget: Option<&'a TurnBudget>,
}

/// A choice before it is numbered.
type Item = Choice;

/// Rule summaries' and healing's option ids.
const SECOND_WIND: &str = "fighter/second_wind";
const LAY_ON_HANDS: &str = "paladin/lay_on_hands";

// DEPRECATED(AGT-180): drop: numbered choices go into the agents' and the app's hands (F36, Stas,
// 2026-12-11; decision 0123).
/// The numbered list for the human's options. In a fight it ends with a move pick (anchors and
/// the creatures the human can see) and End turn; out of combat moving is the DM's call, made in
/// words. `rested` is out of a fight with the human's character at full Hit Points (their own
/// sheet): no Second Wind line, and one potion line that opens its targets (AGT-114; TS
/// `buildChoices`).
pub fn build_choices(
    result: &Listing<'_>,
    state: Option<&State>,
    combat: bool,
    talk: SeatTalk<'_>,
    rested: bool,
) -> Vec<Choice> {
    let about = |option: &ActionOption| about_of(option, talk.names);
    // Out of a fight the actions that only a fight has stay off the list (run 2026-11-13); words
    // still start one.
    let mut items: Vec<Item> = result
        .options
        .iter()
        .filter(|o| {
            combat || (!fight_only(&o.option_id.0) && !(rested && o.option_id.0 == SECOND_WIND))
        })
        .flat_map(|option| {
            let own = about(option);
            option_items(option, talk, !combat && rested)
                .into_iter()
                .map(move |item| tagged(item, &own, &dash_about()))
        })
        .collect();
    if combat && let Some(state) = state {
        let moves = move_items(state, reach_of(result, state).as_ref(), talk);
        let dash = result.options.iter().find(|o| o.option_id.0 == "dash");
        if !moves.is_empty() {
            let item = Item {
                label: talk.words.move_menu().to_owned(),
                next: Some(numbered(moves)),
                ..blank()
            };
            let dash = dash.map_or_else(dash_about, about);
            items.push(tagged(item, &about_id("move"), &dash));
        }
    }
    if combat && result.can_end_turn {
        items.push(Item {
            label: talk.words.end_turn().to_owned(),
            act: Some(ChoiceAct::EndTurn {}),
            about: Some(about_id("end_turn")),
            ..blank()
        });
    }
    numbered(items)
}

/// Actions with a use only in a fight: attacks, Dash, Disengage, Dodge, Action Surge, Rage and
/// the like (TS `fightOnly`).
pub fn fight_only(id: &str) -> bool {
    const FIGHT_ONLY: [&str; 8] = [
        "dash",
        "disengage",
        "dodge",
        "fighter/action_surge",
        "help/assist_attack_roll",
        "monster/nimble_escape",
        "barbarian/rage",
        "barbarian/extend_rage",
    ];
    const ATTACKS: [&str; 6] = [
        "melee_attack",
        "ranged_attack",
        "unarmed_attack",
        "opportunity_attack",
        "barbarian/reckless_attack",
        "dragonborn/breath_weapon",
    ];
    FIGHT_ONLY.contains(&id)
        || ATTACKS.iter().any(|a| {
            id.strip_prefix(a)
                .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
        })
}

/// A choice with nothing set: spread it under the fields a line has.
pub(crate) fn blank() -> Item {
    Item {
        number: 0,
        label: String::new(),
        act: None,
        next: None,
        name: None,
        target: None,
        about: None,
    }
}

/// A list line's `about` with only its id.
pub(crate) fn about_id(id: &str) -> ChoiceAbout {
    ChoiceAbout {
        id: id.to_owned(),
        cost: None,
        summary: None,
        heals: None,
        recommended: None,
    }
}

fn dash_about() -> ChoiceAbout {
    about_id("dash")
}

fn about_of(option: &ActionOption, names: &SeatNames) -> ChoiceAbout {
    // A rule summary the dictionary lacks stays off a Russian seat rather than read in English.
    let english = if names.language == Language::Ru {
        None
    } else {
        option.summary.as_deref()
    };
    ChoiceAbout {
        id: option.option_id.0.clone(),
        cost: Some(option.cost.clone()),
        summary: names
            .summary(&option.option_id.0, english)
            .filter(|s| !s.is_empty()),
        heals: heals(option).then_some(true),
        recommended: None,
    }
}

/// Moves that restore Hit Points, so a seat can offer healing only for someone hurt (nat20-app
/// design §7.1) without guessing from the id: Second Wind, Lay On Hands, a healing potion, the
/// SRD's healing spells.
fn heals(option: &ActionOption) -> bool {
    const HEALING_SPELLS: [&str; 10] = [
        "cure_wounds",
        "healing_word",
        "mass_cure_wounds",
        "mass_healing_word",
        "prayer_of_healing",
        "heal",
        "mass_heal",
        "regenerate",
        "aura_of_vitality",
        "goodberry",
    ];
    if [SECOND_WIND, LAY_ON_HANDS].contains(&option.option_id.0.as_str()) {
        return true;
    }
    if let Some(item) = &option.item {
        return item.id.contains("healing");
    }
    option
        .option_id
        .0
        .strip_prefix("cast/")
        .map(|rest| rest.split('/').next().unwrap_or(rest))
        .is_some_and(|spell| !spell.is_empty() && HEALING_SPELLS.contains(&spell))
}

/// An item and the follow-up picks under it, marked with the option they play. A Dash-and-move
/// line plays Dash.
fn tagged(item: Item, about: &ChoiceAbout, dash: &ChoiceAbout) -> Item {
    let own = if matches!(item.act, Some(ChoiceAct::DashMove { .. })) {
        dash
    } else {
        about
    };
    Item {
        about: Some(own.clone()),
        next: item
            .next
            .map(|next| next.into_iter().map(|c| tagged(c, about, dash)).collect()),
        ..item
    }
}

/// The road's own lines after the human's options (AGT-80), when the human may drive the caravan
/// and no card waits: move on, make camp, and take rooms where there is an inn. Numbered from
/// `first`. With an NPC owner, or on the road, moving on goes the caravan's own way; a human who
/// owns the caravan picks a road out of the place it is in, one line per road.
///
/// The engine's miles left today decide which paces show: no line moves on once the day's travel
/// is spent, and while some is left a fast line joins the normal one when the next stop is out of
/// reach today at a normal pace but within it at a fast one, on a road that allows it (TS
/// `roadChoices`).
pub fn road_choices(
    world: &WorldPlayer,
    first: u32,
    human: Option<&Handle>,
    talk: SeatTalk<'_>,
) -> Vec<Choice> {
    let w = talk.words;
    // Once the contract is done the journey is over: the caravan goes nowhere more this run (B7).
    if !world.drives || world.card.is_some() || world.escort.as_ref().is_some_and(|e| e.done) {
        return Vec::new();
    }
    // A Hired Blade may walk ahead as the scout (AGT-90): one line for the road, not one per leg,
    // gone once the human is the scout.
    let scouts = human.is_some_and(|h| {
        world.scout.as_ref() != Some(h)
            && world
                .escort
                .as_ref()
                .is_some_and(|e| e.blades.iter().any(|b| &b.handle == h))
    });
    let at = match &world.at {
        WorldPosition::At { place } => Some(place.as_str()),
        WorldPosition::OnRoad { .. } => None,
    };
    let here = at.and_then(|at| world.places.iter().find(|p| p.id == at));
    let place_name = |id: &str| {
        // The last place of an id, as a JS `Map` built from the list keeps it.
        world
            .places
            .iter()
            .rfind(|p| p.id == id)
            .map(|p| talk.names.place(&p.id, Some(&p.name)))
    };
    let owns = !world.caravan.owner.contains(':');
    let today = &world.today;
    let normal = today.normal > 0;
    let fast_today = |miles: u32, max_pace: Option<Pace>| {
        today.normal > 0
            && max_pace == Some(Pace::Fast)
            && miles > today.normal
            && miles <= today.fast
    };
    let pace_of = |road: &str| {
        world
            .roads
            .iter()
            .find(|r| r.id == road)
            .map(|r| r.max_pace)
            .or_else(|| {
                world
                    .unexplored
                    .iter()
                    .find(|r| r.id == road)
                    .map(|r| r.max_pace)
            })
    };
    let other_end = |road: &str, from: &str| {
        world
            .roads
            .iter()
            .find(|r| r.id == road)
            .map(|r| if r.from == from { &r.to } else { &r.from })
    };
    let travel = |pace: Pace, to: Option<&str>| ChoiceAct::Travel {
        pace,
        to: to.map(str::to_owned),
    };
    let line = |label: String, act: ChoiceAct, id: &str| Item {
        label,
        act: Some(act),
        about: Some(about_id(id)),
        ..blank()
    };
    let mut items: Vec<Item> = Vec::new();
    if let Some(at) = at.filter(|_| owns) {
        for r in world.roads.iter().filter(|r| r.from == at || r.to == at) {
            let end_id = if r.from == at { &r.to } else { &r.from };
            let end = place_name(end_id).unwrap_or_else(|| end_id.clone());
            let miles = i64::from(r.miles);
            if normal {
                let act = travel(Pace::Normal, Some(&r.id));
                items.push(line(w.take_road(&end, miles), act, "travel"));
            }
            if fast_today(r.miles, Some(r.max_pace)) {
                let act = travel(Pace::Fast, Some(&r.id));
                items.push(line(w.take_road_fast(&end, miles), act, "travel"));
            }
        }
        for r in world.unexplored.iter().filter(|r| r.from == at) {
            let miles = i64::from(r.miles);
            if normal {
                let act = travel(Pace::Normal, Some(&r.id));
                items.push(line(w.unexplored(miles), act, "travel"));
            }
            if fast_today(r.miles, Some(r.max_pace)) {
                let act = travel(Pace::Fast, Some(&r.id));
                items.push(line(w.unexplored_fast(miles), act, "travel"));
            }
        }
    } else {
        if normal {
            let act = travel(Pace::Normal, None);
            items.push(line(w.move_on().to_owned(), act, "travel"));
        }
        // The next stretch: the rest of this road, or the merchant's next leg.
        let next = match &world.at {
            WorldPosition::OnRoad {
                road,
                came_from,
                miles_left,
            } => Some((*miles_left, road.as_str(), other_end(road, came_from))),
            WorldPosition::At { .. } => world
                .trip
                .as_ref()
                .and_then(|t| t.legs.first())
                .map(|l| (l.miles, l.road.as_str(), Some(&l.to))),
        };
        if let Some((miles, road, to)) = next
            && fast_today(miles, pace_of(road))
        {
            let to = to.and_then(|to| place_name(to));
            let act = travel(Pace::Fast, None);
            items.push(line(w.push_on(to.as_deref()), act, "travel"));
        }
    }
    items.push(line(
        w.make_camp().to_owned(),
        ChoiceAct::RestNight { at: Lodging::Camp },
        "rest_night",
    ));
    if here.is_some_and(|p| p.inn_cp.is_some()) {
        items.push(line(
            w.take_rooms().to_owned(),
            ChoiceAct::RestNight { at: Lodging::Inn },
            "rest_night",
        ));
    }
    if scouts {
        items.push(line(w.scout().to_owned(), ChoiceAct::Scout {}, "scout"));
    }
    items
        .into_iter()
        .zip(first..)
        .map(|(item, number)| Choice { number, ..item })
        .collect()
}

// DEPRECATED(AGT-164): replace down to `card_choices`: the human's numbered choices at a drawn
// scene's decision, where the vote stays (0062); the card format and `OWN_MOVE` go (F11; decision
// 0124).
/// A road card as [`card_choices`] reads it: the player's own view or the DM's.
pub struct CardSeen<'a> {
    /// Each choice's id and text.
    pub choices: Vec<(&'a str, &'a str)>,
    /// Who said which choice, in order.
    pub said: Vec<(&'a Handle, &'a str)>,
    /// The own move, when one was made: whose, and its skill.
    pub own_move: Option<(&'a Handle, Skill)>,
}

impl<'a> CardSeen<'a> {
    /// The card as the human's world view has it.
    pub fn player(card: &'a CardPlayer) -> Self {
        Self {
            choices: card
                .choices
                .iter()
                .map(|c: &CardChoiceView| (c.id.as_str(), c.text.as_str()))
                .collect(),
            said: card
                .said
                .iter()
                .map(|s| (&s.actor, s.choice.as_str()))
                .collect(),
            own_move: card.own_move.as_ref().map(|m| (&m.actor, m.skill)),
        }
    }

    /// The card as the DM's world view has it.
    pub fn dm(card: &'a CardDm) -> Self {
        Self {
            choices: card
                .choices
                .iter()
                .map(|c: &CardChoiceDm| (c.id.as_str(), c.text.as_str()))
                .collect(),
            said: card
                .said
                .iter()
                .map(|s| (&s.actor, s.choice.as_str()))
                .collect(),
            own_move: card.own_move.as_ref().map(|m| (&m.actor, m.skill)),
        }
    }
}

/// The choice id an own move takes on a card (API-56).
pub const OWN_MOVE: &str = "own_move";

/// A road card as the human's numbered choices (AGT-80): one per choice, an own move (API-56) in
/// the words its player said, with its skill. The second value, the preset, is the choice most of
/// the others gave (the first of them on a tie), or the first choice: the loop's fallbacks go
/// with it. The human's card takes no Enter (AGT-101): the others' choice is named, never preset
/// (TS `cardChoices`).
pub fn card_choices(
    card: &CardSeen<'_>,
    words: Seat,
    me: Option<&Handle>,
    names: &SeatNames,
) -> (Vec<Choice>, u32) {
    let count = |choice: &str| card.said.iter().filter(|(_, c)| *c == choice).count();
    let mut top: Option<&str> = None;
    for (_, choice) in &card.said {
        if top.is_none_or(|t| count(choice) > count(t)) {
            top = Some(choice);
        }
    }
    let text = |id: &str, text: &str| match card.own_move {
        Some((actor, skill)) if id == OWN_MOVE => {
            let who = if names.language == Language::En {
                capitalized(&actor.0)
            } else {
                names.person(&actor.0)
            };
            words.own_move_choice(me == Some(actor), &who, text, skill)
        }
        _ => text.to_owned(),
    };
    let choices = card
        .choices
        .iter()
        .zip(1..)
        .map(|((id, t), number)| Choice {
            number,
            label: if Some(*id) == top {
                format!("{} {}", text(id, t), words.others_choice())
            } else {
                text(id, t)
            },
            about: Some(about_id(id)),
            ..blank()
        })
        .collect();
    let at = card
        .choices
        .iter()
        .position(|(id, _)| Some(*id) == top)
        .map_or(1, |i| i as u32 + 1);
    (choices, at)
}

/// Whether the card takes an own move now (decision 0081): none is among its choices. One at a
/// time; after a fall it takes another (TS `takesMove`).
pub fn takes_move<'a>(mut choice_ids: impl Iterator<Item = &'a str>) -> bool {
    !choice_ids.any(|id| id == OWN_MOVE)
}

/// The first letter raised, as JS's `charAt(0).toUpperCase()` does on an ASCII handle.
fn capitalized(handle: &str) -> String {
    let mut chars = handle.chars();
    chars
        .next()
        .map_or_else(String::new, |c| c.to_uppercase().chain(chars).collect())
}

/// A level-up choice as the human's numbered lines (AGT-80): first the recommended pick in one
/// line, which Enter takes, then each option with its plain summary. `picked` are the ids already
/// chosen when the choice wants more than one (TS `levelUpChoices`).
pub fn level_up_choices(
    choice: &LevelUpChoice,
    picked: &[String],
    talk: SeatTalk<'_>,
) -> Vec<Choice> {
    let name = |id: &str| {
        choice
            .options
            .iter()
            .rfind(|o| o.id == id)
            .map(|o| talk.names.thing(&o.id, &o.name))
    };
    let recommended = choice
        .recommended
        .iter()
        .map(|id| name(id).unwrap_or_else(|| id.clone()))
        .collect::<Vec<_>>()
        .join(", ");
    let mut out = vec![Choice {
        number: 1,
        label: talk.words.recommended(&recommended),
        about: Some(about_id("recommended")),
        ..blank()
    }];
    let open = choice.options.iter().filter(|o| !picked.contains(&o.id));
    for (o, number) in open.zip(2..) {
        // A line the dictionary lacks stays off a Russian seat rather than read in English.
        let summary = talk
            .names
            .level_up_line(&o.id, o.summary.as_deref())
            .filter(|s| !s.is_empty());
        let named = name(&o.id).unwrap_or_default();
        // The name and the summary apart too, and the suggested picks marked, for the app's
        // level-up page (CON-88).
        let about = ChoiceAbout {
            summary: summary.clone(),
            recommended: choice.recommended.contains(&o.id).then_some(true),
            ..about_id(&o.id)
        };
        out.push(Choice {
            number,
            label: match summary {
                Some(s) => format!("{named}: {s}"),
                None => named.clone(),
            },
            name: Some(named),
            about: Some(about),
            ..blank()
        });
    }
    out
}

// DEPRECATED(AGT-180): drop: numbered choices go into the agents' and the app's hands (F36, Stas,
// 2026-12-11; decision 0123).
/// One line per choice, as the human reads them (TS `choiceLines`).
pub fn choice_lines(choices: &[Choice]) -> Vec<String> {
    choices
        .iter()
        .map(|c| format!("{}. {}", c.number, c.label))
        .collect()
}

fn numbered(items: Vec<Item>) -> Vec<Choice> {
    items
        .into_iter()
        .zip(1..)
        .map(|(item, number)| Choice { number, ..item })
        .collect()
}

fn submit(
    option: &ActionOption,
    targets: Vec<Handle>,
    variant: Option<&str>,
    aim: Option<&Aim>,
) -> ChoiceAct {
    ChoiceAct::Submit {
        decision: DecisionInput {
            option_id: option.option_id.0.clone(),
            targets: (!targets.is_empty()).then(|| targets.into_iter().map(|h| h.0).collect()),
            variant: variant.filter(|v| !v.is_empty()).map(str::to_owned),
            aim: aim.cloned(),
        },
    }
}

fn by_distance(targets: &[TargetCandidate]) -> Vec<&TargetCandidate> {
    let mut sorted: Vec<&TargetCandidate> = targets.iter().collect();
    sorted.sort_by(|a, b| {
        f64::from(a.distance_ft)
            .total_cmp(&f64::from(b.distance_ft))
            .then_with(|| str::cmp(&a.handle.0, &b.handle.0))
    });
    sorted
}

/// A target as an option names it (AGT-47 C3): its handle, and `(walk)` when the human walks to
/// it first. The side and the feet are the panel's, said once there.
fn target_label(t: &TargetCandidate, talk: SeatTalk<'_>) -> String {
    let walk = if t.in_range { "" } else { talk.words.walk() };
    format!("{}{walk}", talk.names.who(&t.handle.0))
}

fn target_items(
    option: &ActionOption,
    targets: &[&TargetCandidate],
    talk: SeatTalk<'_>,
    variant: Option<&str>,
    name: &str,
) -> Vec<Item> {
    targets
        .iter()
        .map(|t| Item {
            label: format!("{name} → {}", target_label(t, talk)),
            name: Some(name.to_owned()),
            act: Some(submit(option, vec![t.handle.clone()], variant, None)),
            target: Some(ChoiceTarget {
                handle: t.handle.clone(),
                side: t.side,
                in_range: t.in_range,
                name: Some(talk.names.who(&t.handle.0)),
            }),
            ..blank()
        })
        .collect()
}

fn option_items(option: &ActionOption, talk: SeatTalk<'_>, rested: bool) -> Vec<Item> {
    let name = talk.names.option(&option.option_id.0, &option.name);
    let variant_name = |variant: &str, english: &str| talk.names.variant(variant, english);
    let targets = by_distance(&option.targets);
    let opens = |label: String, next: Vec<Item>| Item {
        label,
        next: Some(numbered(next)),
        ..blank()
    };
    match option.targeting {
        Targeting::None | Targeting::OnSelf => {
            if option.variants.is_empty() {
                vec![Item {
                    label: name,
                    act: Some(submit(option, Vec::new(), None, None)),
                    ..blank()
                }]
            } else {
                option
                    .variants
                    .iter()
                    .map(|v| Item {
                        label: format!("{name}: {}", variant_name(&v.variant, &v.name)),
                        act: Some(submit(option, Vec::new(), Some(&v.variant), None)),
                        ..blank()
                    })
                    .collect()
            }
        }
        Targeting::Single => {
            // An item on the ground (Pick up, §4.19): one line for each, named as the sheet
            // names the thing; there is no creature to mark.
            if targets.is_empty() && !option.items.is_empty() {
                let mut items: Vec<&ItemCandidate> = option.items.iter().collect();
                items.sort_by(|a, b| a.distance_ft.total_cmp(&b.distance_ft));
                return items
                    .into_iter()
                    .map(|i| {
                        let walk = if i.in_range { "" } else { talk.words.walk() };
                        Item {
                            label: format!("{name} → {}{walk}", talk.names.thing(&i.item, &i.name)),
                            name: Some(name.clone()),
                            act: Some(submit(option, vec![i.handle.clone()], None, None)),
                            ..blank()
                        }
                    })
                    .collect();
            }
            if targets.is_empty() {
                return Vec::new();
            }
            // Escape targets the grappler (core #160, ENG-71). Held by one, there is nobody to
            // pick: its two ways out stay one line each, aimed at that grappler.
            if option.option_id.0 == ESCAPE
                && let [only] = targets.as_slice()
            {
                return option
                    .variants
                    .iter()
                    .map(|v| Item {
                        label: format!("{name}: {}", variant_name(&v.variant, &v.name)),
                        act: Some(submit(
                            option,
                            vec![only.handle.clone()],
                            Some(&v.variant),
                            None,
                        )),
                        ..blank()
                    })
                    .collect();
            }
            if !option.variants.is_empty() {
                let variants = option
                    .variants
                    .iter()
                    .map(|v| {
                        let lines = target_items(option, &targets, talk, Some(&v.variant), &name);
                        opens(
                            format!("{name}: {}…", variant_name(&v.variant, &v.name)),
                            lines,
                        )
                    })
                    .collect();
                return vec![opens(format!("{name}…"), variants)];
            }
            // An attack (or Help with one) whose only targets this turn are the party is left
            // out: picking it opened a list of friends when no foe was in reach (AGT-28). Words
            // to the DM still reach it. Options meant for friends, such as Help Stabilize, stay.
            if option.option_id.0.contains("attack")
                && targets.iter().all(|t| t.side == Side::Party)
            {
                return Vec::new();
            }
            // Hostile targets in reach get their own lines; with none in reach, the nearest
            // hostile does. A potion is for a friend, so it lists the creatures on no hostile side
            // instead (you first).
            let wanted: Vec<&TargetCandidate> = targets
                .iter()
                .copied()
                .filter(|t| {
                    if option.item.is_some() {
                        t.side != Side::Hostile
                    } else {
                        t.side == Side::Hostile
                    }
                })
                .collect();
            // At full Hit Points on the road a potion is one line that opens its targets, never a
            // line per target (AGT-114).
            if rested && option.item.is_some() {
                return if wanted.is_empty() {
                    Vec::new()
                } else {
                    let lines = target_items(option, &wanted, talk, None, &name);
                    vec![opens(format!("{name}…"), lines)]
                };
            }
            let in_reach: Vec<&TargetCandidate> =
                wanted.iter().copied().filter(|t| t.in_range).collect();
            let quick: Vec<&TargetCandidate> = if in_reach.is_empty() {
                wanted.into_iter().take(1).collect()
            } else {
                in_reach
            };
            let rest: Vec<&TargetCandidate> = targets
                .iter()
                .copied()
                .filter(|t| !quick.iter().any(|q| std::ptr::eq(*q, *t)))
                .collect();
            let mut lines = target_items(option, &quick, talk, None, &name);
            if !rest.is_empty() {
                let another = if quick.is_empty() {
                    ""
                } else {
                    talk.words.another_target()
                };
                let next = target_items(option, &rest, talk, None, &name);
                lines.push(opens(format!("{name}{another}…"), next));
            }
            lines
        }
        Targeting::Multiple => {
            if targets.is_empty() {
                return Vec::new();
            }
            let spread: Vec<Handle> = targets
                .iter()
                .filter(|t| t.in_range)
                .take(option.max_targets as usize)
                .map(|t| t.handle.clone())
                .collect();
            let mut lines = Vec::new();
            if spread.len() > 1 {
                lines.push(Item {
                    label: format!("{name} → {}", talk.names.list(&spread)),
                    act: Some(submit(option, spread, None, None)),
                    ..blank()
                });
            }
            lines.extend(target_items(option, &targets, talk, None, &name));
            vec![opens(format!("{name}…"), lines)]
        }
        Targeting::Area => {
            let aims = option.area.as_ref().map_or(&[][..], |a| a.aims.as_slice());
            if aims.is_empty() {
                return Vec::new();
            }
            let lines = aims
                .iter()
                .map(|a| Item {
                    label: talk.words.aim_at(
                        &name,
                        &aim_label(&a.aim, talk.names),
                        &talk.names.list(&a.catches),
                    ),
                    act: Some(submit(option, Vec::new(), None, Some(&a.aim))),
                    ..blank()
                })
                .collect();
            vec![opens(format!("{name}…"), lines)]
        }
        // No option aims at a bare point yet (protocol §4.4); the DM maps one from words.
        Targeting::Point => Vec::new(),
    }
}

fn aim_label(aim: &Aim, names: &SeatNames) -> String {
    match aim {
        Aim::Creature { handle } => names.who(&handle.0),
        Aim::Anchor { anchor } => names.anchor(anchor, anchor),
        Aim::Point { point } => format!("({}, {})", feet(point.x_ft), feet(point.y_ft)),
    }
}

/// How far the human can walk this turn, and how much farther a Dash at this prompt would take
/// them.
struct Reach {
    movement_ft: f64,
    dash_ft: Option<f64>,
}

fn reach_of(result: &Listing<'_>, state: &State) -> Option<Reach> {
    let budget = result.budget?;
    let State::Player { me, .. } = state else {
        return None;
    };
    // A Dash adds the creature's Speed again (SRD 5.2.1, Dash), and each Dash this turn adds it
    // once more (core counts every Dash instance), so `me.speed_ft` is the Speed times one plus
    // the Dashes.
    let dashes = me.effects.iter().filter(|e| e.id == "dash").count();
    let dash = result.options.iter().any(|o| o.option_id.0 == "dash");
    let speed = f64::round(f64::from(me.speed_ft) / (1 + dashes) as f64);
    Some(Reach {
        movement_ft: f64::from(budget.movement_ft),
        dash_ft: dash.then_some(speed),
    })
}

/// Where the human can walk: next to a creature it can see (hostile first), or to a place. A
/// destination farther than this turn's movement says so, since the walk stops short, and when a
/// Dash would get there a line to Dash and walk follows it. Distances are straight lines and
/// "next to" means 5 ft away, so a crooked route can still stop short; the engine walks it as far
/// as it goes.
fn move_items(state: &State, reach: Option<&Reach>, talk: SeatTalk<'_>) -> Vec<Item> {
    let w = talk.words;
    let State::Player {
        others, anchors, ..
    } = state
    else {
        return Vec::new();
    };
    let side_order = |side: Side| match side {
        Side::Hostile => 0,
        Side::Neutral => 1,
        Side::Party => 2,
    };
    let mut creatures: Vec<_> = others
        .iter()
        .filter(|c| c.health != HealthBand::Down)
        .collect();
    creatures.sort_by(|a, b| {
        side_order(a.side)
            .cmp(&side_order(b.side))
            .then(f64::from(a.distance_ft).total_cmp(&f64::from(b.distance_ft)))
            .then_with(|| str::cmp(&a.handle.0, &b.handle.0))
    });
    let mut places: Vec<_> = anchors.iter().collect();
    places.sort_by(|a, b| {
        f64::from(a.distance_ft)
            .total_cmp(&f64::from(b.distance_ft))
            .then_with(|| str::cmp(&a.id, &b.id))
    });
    let mut items = Vec::new();
    for c in creatures {
        let who = talk.names.who(&c.handle.0);
        let about = format!("{}, {}", w.side(c.side), w.feet(feet(c.distance_ft)));
        let target = ChoiceTarget {
            handle: c.handle.clone(),
            side: c.side,
            in_range: false,
            name: Some(who.clone()),
        };
        items.extend(walk_items(
            &w.next_to(&who),
            &about,
            (f64::from(c.distance_ft) - 5.0).max(0.0),
            &MoveTarget::Creature {
                handle: c.handle.clone(),
            },
            reach,
            w,
            Some(target),
        ));
    }
    for a in places {
        items.extend(walk_items(
            &w.to_place(&talk.names.anchor(&a.id, &a.name)),
            &w.feet(feet(a.distance_ft)),
            f64::from(a.distance_ft),
            &MoveTarget::Anchor {
                anchor: a.id.clone(),
            },
            reach,
            w,
            None,
        ));
    }
    items
}

/// The line to walk somewhere, and the line to Dash and walk there when only a Dash reaches it.
fn walk_items(
    place: &str,
    about: &str,
    need_ft: f64,
    to: &MoveTarget,
    reach: Option<&Reach>,
    words: Seat,
    target: Option<ChoiceTarget>,
) -> Vec<Item> {
    let short = reach.filter(|r| need_ft > r.movement_ft);
    let stops = short.map_or_else(String::new, |r| words.stops_short(r.movement_ft as i64));
    let walk = Item {
        label: words.move_to(place, &format!("{about}{stops}")),
        act: Some(ChoiceAct::Move { to: to.clone() }),
        target,
        ..blank()
    };
    match short.and_then(|r| r.dash_ft.map(|d| (r, d))) {
        Some((r, dash_ft)) if need_ft <= r.movement_ft + dash_ft => vec![
            walk,
            Item {
                label: words.dash_move(place, about),
                act: Some(ChoiceAct::DashMove { to: to.clone() }),
                ..blank()
            },
        ],
        _ => vec![walk],
    }
}

/// The Escape option's id (CON-72).
const ESCAPE: &str = "escape";
/// Escape's two variants, each by the skill it checks.
const ESCAPE_BY: [(Skill, &str); 2] = [
    (Skill::Athletics, "escape/athletics"),
    (Skill::Acrobatics, "escape/acrobatics"),
];

/// Marks the way out of a grapple the hero is better at: of the Escape option's two variants,
/// the one whose skill has the higher check bonus on the hero's own sheet gets " (your strong
/// side)" after its label (CON-72). On a tie neither is marked. Follow-up picks are marked too.
pub fn mark_strong_side(choices: &mut [Choice], sheet: &Sheet, words: Seat) {
    let bonus = |skill: Skill| {
        sheet
            .skills
            .iter()
            .find(|line| line.skill == skill)
            .map(|line| line.bonus)
    };
    let [(athletics, by_strength), (acrobatics, by_agility)] = ESCAPE_BY;
    let (Some(a), Some(b)) = (bonus(athletics), bonus(acrobatics)) else {
        return;
    };
    let better = match a.cmp(&b) {
        std::cmp::Ordering::Greater => by_strength,
        std::cmp::Ordering::Less => by_agility,
        std::cmp::Ordering::Equal => return,
    };
    mark_variant(choices, better, words.strong_side());
}

fn mark_variant(choices: &mut [Choice], variant: &str, mark: &str) {
    for choice in choices {
        if let Some(ChoiceAct::Submit { decision }) = &choice.act
            && decision.option_id == ESCAPE
            && decision.variant.as_deref() == Some(variant)
        {
            choice.label.push_str(mark);
        }
        if let Some(next) = choice.next.as_mut() {
            mark_variant(next, variant, mark);
        }
    }
}

/// The refusal of a pick that a condition a creature laid on the hero explains, naming that
/// creature (CON-72): a Frightened hero's walk towards the one it fears (core's
/// `condition_prevents`), or a Charmed hero's harmful pick at its charmer (core's
/// `invalid_target` from `NotCharmer`). `None` leaves the refusal its usual line.
pub fn condition_refusal(
    reason: Option<RejectReason>,
    act: Option<&ChoiceAct>,
    sources: &[ConditionSource],
    talk: SeatTalk<'_>,
) -> Option<String> {
    let by = |condition: Condition| {
        sources
            .iter()
            .filter(move |s| s.condition == condition)
            .map(|s| &s.by)
    };
    match (reason?, act?) {
        (RejectReason::ConditionPrevents, ChoiceAct::Move { .. } | ChoiceAct::DashMove { .. }) => {
            let feared: Vec<Handle> = by(Condition::Frightened).cloned().collect();
            (!feared.is_empty()).then(|| talk.words.too_afraid_to_near(&talk.names.list(&feared)))
        }
        (RejectReason::InvalidTarget, ChoiceAct::Submit { decision }) => {
            let targets = decision.targets.as_deref().unwrap_or_default();
            let charmer = by(Condition::Charmed).find(|h| targets.contains(&h.0))?;
            Some(talk.words.wont_strike_charmer(&talk.names.who(&charmer.0)))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use nat20_api_contract::{ProficiencyLevel, SkillLine};
    use serde_json::json;

    use super::*;
    use crate::seat_lines::PeopleBook;

    fn names(language: Language) -> SeatNames {
        SeatNames::new(language, Vec::new(), PeopleBook::default())
    }

    /// A level-up's options carry their name and summary apart, and the suggested pick is marked
    /// (CON-88); the list's first line still takes the suggestion.
    #[test]
    fn a_level_up_marks_its_suggested_pick() {
        let choice: LevelUpChoice = serde_json::from_value(json!({
            "prompt_id": "l1", "actor": "hero", "level": 2, "label": "Spell Selection", "picks": 1,
            "options": [
                {"id": "ice_knife", "name": "Ice Knife", "summary": "A shard of ice that bursts."},
                {"id": "longstrider", "name": "Longstrider", "summary": "Walk farther."}
            ],
            "recommended": ["ice_knife"]
        }))
        .expect("a level-up choice");
        let names = names(Language::En);
        let talk = SeatTalk {
            words: Seat(Language::En),
            names: &names,
        };
        let choices = level_up_choices(&choice, &[], talk);
        let about = |i: usize| choices[i].about.clone().expect("about");
        assert_eq!(about(0).id, "recommended");
        assert_eq!(choices[1].name.as_deref(), Some("Ice Knife"));
        assert_eq!(
            about(1).summary.as_deref(),
            Some("A shard of ice that bursts.")
        );
        assert_eq!(about(1).recommended, Some(true));
        assert_eq!(choices[2].label, "Longstrider: Walk farther.");
        assert_eq!(about(2).recommended, None);
    }

    /// The Escape option as `legal_actions` lists it (`contract/fixtures/grapple.jsonl`).
    fn escape() -> ActionOption {
        serde_json::from_value(json!({
            "action": "nat20_core::action.escape",
            "cost": {"action": 1, "bonus_action": 0, "movement_ft": 0, "reaction": 0},
            "max_targets": 1, "name": "Escape", "option_id": "escape", "range_ft": 6.0,
            "summary": "Try to break free of the creature holding you.",
            "targeting": "single",
            "targets": [{"distance_ft": 5.0, "handle": "crab", "in_range": true, "side": "hostile"}],
            "variants": [
                {"name": "Acrobatics", "variant": "escape/acrobatics"},
                {"name": "Athletics", "variant": "escape/athletics"}
            ]
        }))
        .expect("an escape option")
    }

    /// A recorded sheet (`contract/fixtures/cleric_combat.jsonl`) whose only skills are
    /// Athletics and Acrobatics, at these bonuses.
    fn sheet(athletics: i8, acrobatics: i8) -> Sheet {
        let recorded = include_str!("../../../contract/fixtures/cleric_combat.jsonl")
            .lines()
            .map(|line| serde_json::from_str::<serde_json::Value>(line).expect("a fixture line"))
            .find(|line| line["request"]["cmd"] == "get_sheet")
            .expect("a get_sheet line");
        let mut sheet: Sheet =
            serde_json::from_value(recorded["response"]["result"]["sheet"].clone())
                .expect("a sheet");
        sheet.skills = vec![
            SkillLine {
                skill: Skill::Acrobatics,
                bonus: acrobatics,
                proficiency: ProficiencyLevel::None,
            },
            SkillLine {
                skill: Skill::Athletics,
                bonus: athletics,
                proficiency: ProficiencyLevel::Proficient,
            },
        ];
        sheet
    }

    fn escape_labels(language: Language, sheet: &Sheet) -> Vec<String> {
        let names = names(language);
        let talk = SeatTalk {
            words: Seat(language),
            names: &names,
        };
        let options = [escape()];
        let listing = Listing {
            options: &options,
            can_end_turn: false,
            budget: None,
        };
        let mut choices = build_choices(&listing, None, true, talk, false);
        mark_strong_side(&mut choices, sheet, talk.words);
        choices.into_iter().map(|c| c.label).collect()
    }

    /// Pick up in a fight (API-81): one line for each item within reach, named as the sheet names
    /// it, and the submit names the item's handle (`contract/fixtures/ground_fight.jsonl`).
    #[test]
    fn a_pick_up_line_names_the_thing_on_the_ground() {
        let recorded = include_str!("../../../contract/fixtures/ground_fight.jsonl")
            .lines()
            .map(|line| serde_json::from_str::<serde_json::Value>(line).expect("a fixture line"))
            .find(|line| line["request"]["id"] == "gf-5")
            .expect("the listing with a scimitar on the ground");
        let pick_up: ActionOption = serde_json::from_value(
            recorded["response"]["result"]["options"]
                .as_array()
                .expect("options")
                .iter()
                .find(|o| o["option_id"] == "pick_up")
                .expect("a pick_up option")
                .clone(),
        )
        .expect("an option");
        for (language, label) in [
            (Language::Ru, "Поднять → сабля"),
            (Language::En, "Pick Up → Scimitar"),
        ] {
            let names = names(language);
            let talk = SeatTalk {
                words: Seat(language),
                names: &names,
            };
            let items = option_items(&pick_up, talk, false);
            assert_eq!(items.len(), 1);
            assert_eq!(items[0].label, label);
            let Some(ChoiceAct::Submit { decision }) = &items[0].act else {
                panic!("a submit");
            };
            assert_eq!(decision.targets, Some(vec!["scimitar_1".to_string()]));
        }
    }

    /// A grappled hero's two ways out, in the seat's words, the stronger one marked (CON-72).
    #[test]
    fn escape_lines_mark_the_heros_strong_side() {
        assert_eq!(
            escape_labels(Language::Ru, &sheet(5, 1)),
            [
                "Попробовать вырваться: ловкостью",
                "Попробовать вырваться: силой (тебе это лучше удаётся)",
            ]
        );
        assert_eq!(
            escape_labels(Language::En, &sheet(1, 4)),
            [
                "Escape: Acrobatics (you do this better)",
                "Escape: Athletics",
            ]
        );
        // A tie marks neither.
        assert_eq!(
            escape_labels(Language::Ru, &sheet(3, 3)),
            [
                "Попробовать вырваться: ловкостью",
                "Попробовать вырваться: силой"
            ]
        );
    }

    fn sources(condition: Condition, by: &str) -> Vec<ConditionSource> {
        vec![ConditionSource {
            condition,
            by: Handle(by.into()),
        }]
    }

    fn walk() -> ChoiceAct {
        ChoiceAct::Move {
            to: serde_json::from_value(json!({"kind": "creature", "handle": "lion"}))
                .expect("a move target"),
        }
    }

    fn strike(at: &str) -> ChoiceAct {
        ChoiceAct::Submit {
            decision: DecisionInput {
                option_id: "melee_attack/longsword".into(),
                targets: Some(vec![at.into()]),
                variant: None,
                aim: None,
            },
        }
    }

    fn refusal(
        language: Language,
        reason: RejectReason,
        act: &ChoiceAct,
        sources: &[ConditionSource],
    ) -> Option<String> {
        let names = names(language);
        let talk = SeatTalk {
            words: Seat(language),
            names: &names,
        };
        condition_refusal(Some(reason), Some(act), sources, talk)
    }

    /// A Frightened hero's refused step names the one it fears; without a source, or for a
    /// refusal of another kind, the usual line stays (CON-72).
    #[test]
    fn a_frightened_heros_refused_step_names_the_source() {
        let feared = sources(Condition::Frightened, "wolf");
        assert_eq!(
            refusal(
                Language::Ru,
                RejectReason::ConditionPrevents,
                &walk(),
                &feared
            )
            .as_deref(),
            Some("Страх не пускает ближе: там волк.")
        );
        assert_eq!(
            refusal(
                Language::En,
                RejectReason::ConditionPrevents,
                &walk(),
                &feared
            )
            .as_deref(),
            Some("Fear won't let you closer: wolf is there.")
        );
        assert_eq!(
            refusal(Language::Ru, RejectReason::ConditionPrevents, &walk(), &[]),
            None
        );
        let charmed = sources(Condition::Charmed, "wolf");
        assert_eq!(
            refusal(
                Language::Ru,
                RejectReason::ConditionPrevents,
                &walk(),
                &charmed
            ),
            None
        );
        assert_eq!(
            refusal(Language::Ru, RejectReason::NoPath, &walk(), &feared),
            None
        );
    }

    /// A Charmed hero's refused blow at the charmer names it; a blow at another target keeps
    /// the usual line (CON-72).
    #[test]
    fn a_charmed_heros_refused_blow_names_the_charmer() {
        let charmed = sources(Condition::Charmed, "goblin_boss");
        assert_eq!(
            refusal(
                Language::Ru,
                RejectReason::InvalidTarget,
                &strike("goblin_boss"),
                &charmed
            )
            .as_deref(),
            Some("Рука не поднимается на того, кто тебя очаровал: вожак гоблинов.")
        );
        assert_eq!(
            refusal(
                Language::En,
                RejectReason::InvalidTarget,
                &strike("goblin_boss"),
                &charmed
            )
            .as_deref(),
            Some("Your hand won't rise against the one who charmed you: goblin boss.")
        );
        assert_eq!(
            refusal(
                Language::Ru,
                RejectReason::InvalidTarget,
                &strike("wolf"),
                &charmed
            ),
            None
        );
    }
}
