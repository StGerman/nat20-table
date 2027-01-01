//! The human's numbered decisions (M6 spec §3.3 combat step 2, D5; TS `game/src/table/choices.ts`,
//! CON-53): every number becomes a complete command with no model call. Single-target options get
//! one line per hostile target in reach, and a follow-up pick for the rest; variants,
//! multi-target and area options open a follow-up pick from the option's own list. Built only
//! from the human's own `legal_actions` and state, both already projected for the human's viewer.

use indexmap::IndexMap;
use nat20_api_contract::{
    ActionOption, Aim, CardChoiceDm, CardChoiceView, CardDm, CardPlayer, Condition,
    ConditionSource, Handle, HealthBand, ItemCandidate, LevelUpChoice, Lodging, Pace, RejectReason,
    Sheet, Side, Skill, Spot, State, TargetCandidate, Targeting, TurnBudget, WorldPlayer,
    WorldPosition,
};
use nat20_seat_contract::{Choice, ChoiceAbout, ChoiceAct, ChoiceTarget, DecisionInput, Language};

use crate::go_menu::go_choice;
use crate::hold_lines::{RESIST, resist_words};
use crate::pack::place::AnchorKind;
use crate::seat_lines::{SeatNames, feat_to_change, gives_up};
use crate::view::feet;
use crate::words::Seat;

/// How the seat words its lines (AGT-98): its strings and its names, in the run's language.
#[derive(Clone, Copy)]
pub struct SeatTalk<'a> {
    /// The seat's strings.
    pub words: Seat,
    /// The seat's names.
    pub names: &'a SeatNames,
    /// Who lies unconscious: [`build_choices`] fills it from the state, and a target line says it.
    pub down: &'a [Handle],
}

/// What `legal_actions` answers, as the choices read it.
pub struct Listing<'a> {
    /// Whose options they are.
    pub actor: &'a Handle,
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
/// The numbered list for the human's options. In a fight it ends with the "Go" pick
/// ([`go_choice`]; `kinds` is what the place record says each anchor is) and End turn; out of combat moving is the DM's call, made in
/// words. `rested` is out of a fight with the human's character at full Hit Points (their own
/// sheet): no Second Wind line, and one potion line that opens its targets (AGT-114; TS
/// `buildChoices`).
pub fn build_choices(
    result: &Listing<'_>,
    state: Option<&State>,
    combat: bool,
    kinds: Option<&IndexMap<String, AnchorKind>>,
    talk: SeatTalk<'_>,
    rested: bool,
) -> Vec<Choice> {
    let down = state.map_or_else(Vec::new, unconscious);
    let talk = SeatTalk {
        down: &down,
        ..talk
    };
    // Out of a fight the actions that only a fight has stay off the list (run 2026-11-13); words
    // still start one.
    let mut items: Vec<Item> = result
        .options
        .iter()
        .filter(|o| {
            combat || (!fight_only(&o.option_id.0) && !(rested && o.option_id.0 == SECOND_WIND))
        })
        .flat_map(|option| {
            let own = about_of(option, talk.names);
            option_items(result.actor, option, talk, !combat && rested)
                .into_iter()
                .map(move |item| tagged(item, &own))
        })
        .collect();
    // A held creature resists before anything else, a walk too (protocol §4.22).
    let resists = |o: &ActionOption| o.option_id.0 == RESIST;
    if combat
        && !result.options.iter().any(resists)
        && let Some(state) = state
    {
        items.extend(go_choice(result, state, kinds, talk));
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
    const ATTACKS: [&str; 8] = [
        "melee_attack",
        "melee_push_attack",
        "ranged_attack",
        "ranged_push_attack",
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
        pick: None,
        go: None,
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

pub(crate) fn about_of(option: &ActionOption, names: &SeatNames) -> ChoiceAbout {
    // A rule summary the dictionary lacks stays off a Russian seat rather than read in English.
    let english = if names.language == Language::Ru {
        None
    } else {
        option.summary.as_deref()
    };
    let summary = if option.option_id.0 == RESIST {
        Some(resist_words(names.language).1.to_owned())
    } else {
        names.summary(&option.option_id.0, english)
    };
    ChoiceAbout {
        id: option.option_id.0.clone(),
        cost: Some(option.cost.clone()),
        summary: summary.filter(|s| !s.is_empty()),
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

/// An item and the follow-up picks under it, marked with the option they play.
fn tagged(item: Item, about: &ChoiceAbout) -> Item {
    Item {
        about: Some(about.clone()),
        next: item
            .next
            .map(|next| next.into_iter().map(|c| tagged(c, about)).collect()),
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
    let mut items = match &world.at {
        WorldPosition::At { place } if !world.caravan.owner.contains(':') => {
            roads_out(world, place, talk)
        }
        _ => road_on(world, talk),
    };
    items.push(road_item(
        w.make_camp().to_owned(),
        ChoiceAct::RestNight { at: Lodging::Camp },
        "rest_night",
    ));
    let here = match &world.at {
        WorldPosition::At { place } => world.places.iter().find(|p| &p.id == place),
        WorldPosition::OnRoad { .. } => None,
    };
    if here.is_some_and(|p| p.inn_cp.is_some()) {
        items.push(road_item(
            w.take_rooms().to_owned(),
            ChoiceAct::RestNight { at: Lodging::Inn },
            "rest_night",
        ));
    }
    if scouts {
        items.push(road_item(
            w.scout().to_owned(),
            ChoiceAct::Scout {},
            "scout",
        ));
    }
    items
        .into_iter()
        .zip(first..)
        .map(|(item, number)| Choice { number, ..item })
        .collect()
}

fn road_item(label: String, act: ChoiceAct, id: &str) -> Item {
    Item {
        label,
        act: Some(act),
        about: Some(about_id(id)),
        ..blank()
    }
}

fn travel_item(label: String, pace: Pace, to: Option<&str>) -> Item {
    let to = to.map(str::to_owned);
    road_item(label, ChoiceAct::Travel { pace, to }, "travel")
}

/// Whether a stretch is out of reach today at a normal pace but within it at a fast one, on a road
/// that allows it.
fn fast_today(world: &WorldPlayer, miles: u32, max_pace: Option<Pace>) -> bool {
    let today = &world.today;
    today.normal > 0 && max_pace == Some(Pace::Fast) && miles > today.normal && miles <= today.fast
}

fn place_name(world: &WorldPlayer, id: &str, talk: SeatTalk<'_>) -> Option<String> {
    // The last place of an id, as a JS `Map` built from the list keeps it.
    world
        .places
        .iter()
        .rfind(|p| p.id == id)
        .map(|p| talk.names.place(&p.id, Some(&p.name)))
}

/// One line per road out of the place the human's own caravan is at.
fn roads_out(world: &WorldPlayer, at: &str, talk: SeatTalk<'_>) -> Vec<Item> {
    let w = talk.words;
    let normal = world.today.normal > 0;
    let mut items = Vec::new();
    for r in world.roads.iter().filter(|r| r.from == at || r.to == at) {
        let end_id = if r.from == at { &r.to } else { &r.from };
        let end = place_name(world, end_id, talk).unwrap_or_else(|| end_id.clone());
        let miles = i64::from(r.miles);
        if normal {
            let label = w.take_road(&end, miles);
            items.push(travel_item(label, Pace::Normal, Some(&r.id)));
        }
        if fast_today(world, r.miles, Some(r.max_pace)) {
            let label = w.take_road_fast(&end, miles);
            items.push(travel_item(label, Pace::Fast, Some(&r.id)));
        }
    }
    for r in world.unexplored.iter().filter(|r| r.from == at) {
        let miles = i64::from(r.miles);
        if normal {
            items.push(travel_item(w.unexplored(miles), Pace::Normal, Some(&r.id)));
        }
        if fast_today(world, r.miles, Some(r.max_pace)) {
            let label = w.unexplored_fast(miles);
            items.push(travel_item(label, Pace::Fast, Some(&r.id)));
        }
    }
    items
}

/// The caravan's own way on: the rest of this road, or the merchant's next leg.
fn road_on(world: &WorldPlayer, talk: SeatTalk<'_>) -> Vec<Item> {
    let w = talk.words;
    let mut items = Vec::new();
    if world.today.normal > 0 {
        items.push(travel_item(w.move_on().to_owned(), Pace::Normal, None));
    }
    let next = match &world.at {
        WorldPosition::OnRoad {
            road,
            came_from,
            miles_left,
        } => {
            let known = world.roads.iter().find(|r| &r.id == road);
            let end = known.map(|r| if &r.from == came_from { &r.to } else { &r.from });
            Some((*miles_left, road, end))
        }
        WorldPosition::At { .. } => world
            .trip
            .as_ref()
            .and_then(|t| t.legs.first())
            .map(|l| (l.miles, &l.road, Some(&l.to))),
    };
    if let Some((miles, road, to)) = next
        && fast_today(world, miles, max_pace(world, road))
    {
        let to = to.and_then(|to| place_name(world, to, talk));
        items.push(travel_item(w.push_on(to.as_deref()), Pace::Fast, None));
    }
    items
}

/// The fastest pace a road allows, whether or not its far end is known.
fn max_pace(world: &WorldPlayer, road: &str) -> Option<Pace> {
    let known = world.roads.iter().find(|r| r.id == road);
    known.map(|r| r.max_pace).or_else(|| {
        let unexplored = world.unexplored.iter().find(|r| r.id == road);
        unexplored.map(|r| r.max_pace)
    })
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
    let to_change = feat_to_change(&choice.label);
    let name = |id: &str| {
        let option = choice.options.iter().rfind(|o| o.id == id)?;
        match &to_change {
            Some((feat, _)) if id == "keep" => Some(talk.names.kept(feat, &option.name)),
            _ if choice.after_a_rest && id == "keep" => Some(talk.names.kept_ready(&option.name)),
            _ => Some(talk.names.learned(id, &option.name)),
        }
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
        // A line the dictionary lacks stays off a Russian seat rather than read in English. A feat
        // that may be kept or changed is told by its own, and one the hero has by what goes with it.
        let kept = to_change.as_ref().filter(|_| o.id == "keep");
        let told = match kept {
            Some((id, _)) => id,
            None if choice.after_a_rest && o.id == "keep" => match o.summary {
                Some(_) => "keep_this_morning",
                None => "",
            },
            None => &o.id,
        };
        let held = o.id == "keep" || gives_up(&choice.label);
        let summary = held
            .then(|| talk.names.level_up_line(&format!("{told}_held"), None))
            .flatten()
            .or_else(|| talk.names.level_up_line(told, o.summary.as_deref()))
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

pub(crate) fn numbered(items: Vec<Item>) -> Vec<Choice> {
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

/// Who the viewer sees lying unconscious: at 0 Hit Points, or asleep by magic.
fn unconscious(state: &State) -> Vec<Handle> {
    let State::Player { others, .. } = state else {
        return Vec::new();
    };
    others
        .iter()
        .filter(|c| c.health == HealthBand::Down || c.conditions.contains(&Condition::Unconscious))
        .map(|c| c.handle.clone())
        .collect()
}

fn by_distance<'a>(targets: &'a [TargetCandidate], down: &[Handle]) -> Vec<&'a TargetCandidate> {
    let spent = |t: &TargetCandidate| t.side == Side::Hostile && down.contains(&t.handle);
    let mut sorted: Vec<&TargetCandidate> = targets.iter().collect();
    sorted.sort_by(|a, b| {
        spent(a)
            .cmp(&spent(b))
            .then_with(|| f64::from(a.distance_ft).total_cmp(&f64::from(b.distance_ft)))
            .then_with(|| str::cmp(&a.handle.0, &b.handle.0))
    });
    sorted
}

/// Whether the option is a spell for friends, one its caster may take too (API-82): the engine
/// lists the caster among the targets of no other spell.
fn helps(actor: &Handle, option: &ActionOption) -> bool {
    option.spell.is_some() && option.targets.iter().any(|t| t.handle == *actor)
}

/// The targets of a spell for friends: the caster, then whoever is no foe, then the rest, each
/// nearest first.
fn friends_first<'a>(
    actor: &Handle,
    targets: &'a [TargetCandidate],
    down: &[Handle],
) -> Vec<&'a TargetCandidate> {
    let mut sorted = by_distance(targets, down);
    sorted.sort_by_key(|t| (t.side == Side::Hostile, t.handle != *actor));
    sorted
}

/// A target as an option names it (AGT-47 C3): its handle, and `(walk)` when the human walks to
/// it first. The side and the feet are the panel's, said once there. Whoever lies unconscious is
/// said to: a player struck a goblin a companion had already knocked out, thinking it stood (his
/// game of 2027-01-01).
fn target_label(t: &TargetCandidate, talk: SeatTalk<'_>) -> String {
    let walk = if t.in_range { "" } else { talk.words.walk() };
    let down = if talk.down.contains(&t.handle) {
        talk.words.lies_unconscious()
    } else {
        ""
    };
    format!("{}{down}{walk}", talk.names.who(&t.handle.0))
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

fn option_items(
    actor: &Handle,
    option: &ActionOption,
    talk: SeatTalk<'_>,
    rested: bool,
) -> Vec<Item> {
    let mut name = talk.names.option(&option.option_id.0, &option.name);
    // "(Ritual)" alone doesn't say why the spell is listed twice (Vera on CON-112).
    if option.spell.as_ref().is_some_and(|s| s.ritual) {
        let spell = name.split(" (").next().unwrap_or(&name);
        name = format!("{spell} ({})", talk.words.ritual());
    }
    match option.targeting {
        Targeting::None | Targeting::OnSelf if option.variants.is_empty() => vec![Item {
            label: name,
            act: Some(submit(option, Vec::new(), None, None)),
            ..blank()
        }],
        Targeting::None | Targeting::OnSelf => variant_items(option, talk, &name, &[]),
        Targeting::Single => single_items(actor, option, talk, &name, rested),
        Targeting::Multiple => spread_items(actor, option, talk, &name),
        Targeting::Area => area_items(option, talk, &name),
        Targeting::Point => spot_items(option, talk, &name),
    }
}

/// A line that opens a list of its own.
fn opens(label: String, next: Vec<Item>) -> Item {
    Item {
        label,
        next: Some(numbered(next)),
        ..blank()
    }
}

/// One line per variant, each at the same `targets`.
fn variant_items(
    option: &ActionOption,
    talk: SeatTalk<'_>,
    name: &str,
    targets: &[Handle],
) -> Vec<Item> {
    option
        .variants
        .iter()
        .map(|v| Item {
            label: format!("{name}: {}", talk.names.variant(&v.variant, &v.name)),
            act: Some(submit(option, targets.to_vec(), Some(&v.variant), None)),
            ..blank()
        })
        .collect()
}

/// An item on the ground (Pick up, §4.19): one line for each, named as the sheet names the thing;
/// there is no creature to mark.
fn ground_items(option: &ActionOption, talk: SeatTalk<'_>, name: &str) -> Vec<Item> {
    let mut items: Vec<&ItemCandidate> = option.items.iter().collect();
    items.sort_by(|a, b| a.distance_ft.total_cmp(&b.distance_ft));
    items
        .into_iter()
        .map(|i| {
            let walk = if i.in_range { "" } else { talk.words.walk() };
            Item {
                label: format!("{name} → {}{walk}", talk.names.thing(&i.item, &i.name)),
                name: Some(name.to_owned()),
                act: Some(submit(option, vec![i.handle.clone()], None, None)),
                ..blank()
            }
        })
        .collect()
}

/// The lines of an option aimed at one creature.
fn single_items(
    actor: &Handle,
    option: &ActionOption,
    talk: SeatTalk<'_>,
    name: &str,
    rested: bool,
) -> Vec<Item> {
    let targets = if helps(actor, option) {
        friends_first(actor, &option.targets, talk.down)
    } else {
        by_distance(&option.targets, talk.down)
    };
    // With no creature to aim at, only what lies on the ground is left.
    if targets.is_empty() {
        return ground_items(option, talk, name);
    }
    // Escape targets the grappler (core #160, ENG-71). Held by one, there is nobody to pick: its
    // two ways out stay one line each, aimed at that grappler.
    if option.option_id.0 == ESCAPE
        && let [only] = targets.as_slice()
    {
        return variant_items(option, talk, name, std::slice::from_ref(&only.handle));
    }
    if !option.variants.is_empty() {
        let variants = option
            .variants
            .iter()
            .map(|v| {
                let lines = target_items(option, &targets, talk, Some(&v.variant), name);
                let variant = talk.names.variant(&v.variant, &v.name);
                opens(format!("{name}: {variant}…"), lines)
            })
            .collect();
        return vec![opens(format!("{name}…"), variants)];
    }
    // An attack (or Help with one) whose only targets this turn are the party is left
    // out: picking it opened a list of friends when no foe was in reach (AGT-28). Words
    // to the DM still reach it. Options meant for friends, such as Help Stabilize, stay.
    if option.option_id.0.contains("attack") && targets.iter().all(|t| t.side == Side::Party) {
        return Vec::new();
    }
    // A spell for friends is one line that opens its targets, the caster first: the nearest foe in
    // reach is not whom it is for.
    if helps(actor, option) {
        let lines = target_items(option, &targets, talk, None, name);
        return vec![opens(format!("{name}…"), lines)];
    }
    target_lines(option, &targets, talk, name, rested)
}

/// Hostile targets in reach get their own lines; with none in reach, the nearest hostile does. A
/// potion is for a friend, so it lists the creatures on no hostile side instead (you first). The
/// rest are behind one more line.
fn target_lines(
    option: &ActionOption,
    targets: &[&TargetCandidate],
    talk: SeatTalk<'_>,
    name: &str,
    rested: bool,
) -> Vec<Item> {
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
            let lines = target_items(option, &wanted, talk, None, name);
            vec![opens(format!("{name}…"), lines)]
        };
    }
    let in_reach: Vec<&TargetCandidate> = wanted.iter().copied().filter(|t| t.in_range).collect();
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
    let mut lines = target_items(option, &quick, talk, None, name);
    if !rest.is_empty() {
        let another = if quick.is_empty() {
            ""
        } else {
            talk.words.another_target()
        };
        let next = target_items(option, &rest, talk, None, name);
        lines.push(opens(format!("{name}{another}…"), next));
    }
    lines
}

/// The lines of an option aimed at several creatures: at all in reach, then at one.
fn spread_items(
    actor: &Handle,
    option: &ActionOption,
    talk: SeatTalk<'_>,
    name: &str,
) -> Vec<Item> {
    let for_friends = helps(actor, option);
    let targets = if for_friends {
        friends_first(actor, &option.targets, talk.down)
    } else {
        by_distance(&option.targets, talk.down)
    };
    if targets.is_empty() {
        return Vec::new();
    }
    let spread: Vec<Handle> = targets
        .iter()
        .filter(|t| t.in_range && !(for_friends && t.side == Side::Hostile))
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
    lines.extend(target_items(option, &targets, talk, None, name));
    vec![opens(format!("{name}…"), lines)]
}

/// The lines of an option aimed at an area: one for each way to aim it.
fn area_items(option: &ActionOption, talk: SeatTalk<'_>, name: &str) -> Vec<Item> {
    let aims = option.area.as_ref().map_or(&[][..], |a| a.aims.as_slice());
    if aims.is_empty() {
        return Vec::new();
    }
    let lines = aims
        .iter()
        .map(|a| Item {
            label: talk.words.aim_at(
                name,
                &aim_label(&a.aim, talk.names),
                &talk.names.list(&a.catches),
            ),
            act: Some(submit(option, Vec::new(), None, Some(&a.aim))),
            ..blank()
        })
        .collect();
    vec![opens(format!("{name}…"), lines)]
}

/// The lines of an option that goes to a free space (Misty Step, API-101): away from the other
/// side first, then beside each creature and to each place, the nearest first.
fn spot_items(option: &ActionOption, talk: SeatTalk<'_>, name: &str) -> Vec<Item> {
    let mut spots: Vec<&Spot> = option.spots.iter().collect();
    spots.sort_by(|a, b| {
        (a.aim != Aim::Away)
            .cmp(&(b.aim != Aim::Away))
            .then_with(|| a.distance_ft.total_cmp(&b.distance_ft))
    });
    let lines: Vec<Item> = spots
        .into_iter()
        .map(|spot| Item {
            label: match &spot.aim {
                Aim::Away => format!("{name} → {}", talk.words.away_from_foes()),
                Aim::Creature { handle } => talk.words.go_beside(name, &talk.names.who(&handle.0)),
                place => format!("{name} → {}", aim_label(place, talk.names)),
            },
            act: Some(submit(option, Vec::new(), None, Some(&spot.aim))),
            ..blank()
        })
        .collect();
    if lines.is_empty() {
        return Vec::new();
    }
    vec![opens(format!("{name}…"), lines)]
}

fn aim_label(aim: &Aim, names: &SeatNames) -> String {
    match aim {
        // Only an option with `spots` goes there; `spot_items` says it in the seat's words.
        Aim::Away => String::new(),
        Aim::Creature { handle } => names.who(&handle.0),
        Aim::Anchor { anchor } => names.anchor(anchor, anchor),
        Aim::Point { point } => format!("({}, {})", feet(point.x_ft), feet(point.y_ft)),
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
        (
            RejectReason::ConditionPrevents,
            ChoiceAct::Move { .. } | ChoiceAct::DashMove { .. } | ChoiceAct::DisengageMove { .. },
        ) => {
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
            down: &[],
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

    /// The feat a hero may change is told by what it does, in either language, so it can be weighed
    /// against the others (ENG-97).
    #[test]
    fn a_feat_that_may_be_kept_says_what_it_does() {
        let choice: LevelUpChoice = serde_json::from_value(json!({
            "prompt_id": "l1", "actor": "hero", "level": 3, "picks": 1,
            "label": "What to take instead of Defense",
            "options": [
                {"id": "keep", "name": "Keep Defense", "summary": "You are harder to hit."},
                {"id": "archery", "name": "Archery", "summary": "Your arrows fly truer."}
            ],
            "recommended": ["keep"]
        }))
        .expect("a level-up choice");
        let kept = |language| {
            let names = names(language);
            let talk = SeatTalk {
                words: Seat(language),
                names: &names,
                down: &[],
            };
            level_up_choices(&choice, &[], talk)[1].label.clone()
        };
        assert_eq!(kept(Language::En), "Keep Defense: You are harder to hit.");
        assert_eq!(
            kept(Language::Ru),
            "Оставить «Боевой стиль: оборона»: В доспехах по тебе труднее попасть: +1 к защите."
        );
    }

    /// Giving up Lessons of the First Ones takes the talent it taught too, and the line says so in
    /// either language, where a Warlock picks what to give up and where they may keep it (ENG-100).
    #[test]
    fn a_feat_to_give_up_says_what_goes_with_it() {
        let lines = |label: &str, id: &str, name: &str, language| {
            let choice: LevelUpChoice = serde_json::from_value(json!({
                "prompt_id": "l1", "actor": "hero", "level": 3, "picks": 1, "label": label,
                "options": [{"id": id, "name": name, "summary": "The talent goes too."}],
                "recommended": [id]
            }))
            .expect("a level-up choice");
            let names = names(language);
            let talk = SeatTalk {
                words: Seat(language),
                names: &names,
                down: &[],
            };
            level_up_choices(&choice, &[], talk)[1].label.clone()
        };
        let goes =
            "Они научили тебя ещё одному таланту. Откажешься от них, и талант уйдёт вместе с ними.";
        let which = "Eldritch Invocations: one of yours to give up for another";
        let lessons = "Lessons of the First Ones";
        let id = "lessons_of_the_first_ones";
        let instead = format!("What to take instead of {lessons}");
        let keep = format!("Keep {lessons}");
        assert_eq!(
            lines(which, id, lessons, Language::Ru),
            format!("Уроки Первых: {goes}")
        );
        assert_eq!(
            lines(&instead, "keep", &keep, Language::Ru),
            format!("Оставить «Уроки Первых»: {goes}")
        );
        assert_eq!(
            lines(&instead, "keep", &keep, Language::En),
            format!("{keep}: The talent goes too.")
        );
    }

    /// Whoever a companion knocked out is said to lie unconscious, after the foes who still stand:
    /// a player struck one dead, thinking it stood (his game of 2027-01-01).
    #[test]
    fn a_target_that_lies_unconscious_is_named_so_and_comes_last() {
        let seen = include_str!("../../../contract/fixtures/spare.jsonl")
            .lines()
            .map(|line| serde_json::from_str::<serde_json::Value>(line).expect("a fixture line"))
            .find(|line| line["request"]["id"] == "sp-12")
            .expect("what Maren sees after a blow held back");
        let state: State = serde_json::from_value(seen["response"]["result"]["state"].clone())
            .expect("a player's view");
        let target = |handle: &str, feet: f64, in_range: bool| json!({"handle": handle, "side": "hostile", "distance_ft": feet, "in_range": in_range});
        let option: ActionOption = serde_json::from_value(json!({
            "action": "nat20_core::action.weapon.melee_attack", "name": "Longsword attack",
            "option_id": "melee_attack/longsword", "targeting": "single", "max_targets": 1,
            "cost": {"action": 1, "bonus_action": 0, "movement_ft": 0, "reaction": 0},
            "range_ft": 5.0, "variants": [],
            "targets": [target("goblin_1", 3.0, true), target("wolf_1", 5.0, true), target("wolf_2", 30.0, false)]
        }))
        .expect("an option");
        let actor = Handle("maren".into());
        let labels = |language: Language| -> Vec<String> {
            let names = names(language);
            let talk = SeatTalk {
                words: Seat(language),
                names: &names,
                down: &[],
            };
            let listing = Listing {
                actor: &actor,
                options: std::slice::from_ref(&option),
                can_end_turn: false,
                budget: None,
            };
            build_choices(&listing, Some(&state), true, None, talk, false)
                .into_iter()
                .filter(|c| c.about.as_ref().is_some_and(|a| a.id == option.option_id.0))
                .map(|c| c.label)
                .collect()
        };
        assert_eq!(
            labels(Language::Ru),
            [
                "Удар длинным мечом → волк 1",
                "Удар длинным мечом → гоблин 1, без сознания",
                "Удар длинным мечом, другая цель…",
            ]
        );
        assert_eq!(
            labels(Language::En)[1],
            "Longsword attack → goblin 1, unconscious"
        );
    }

    /// Misty Step opens a list of its own: away from the enemies first, then the nearest spaces,
    /// each sent as the aim that names it (API-101).
    #[test]
    fn misty_step_offers_the_free_spaces() {
        let at = json!({"x_ft": 0.0, "y_ft": 0.0, "z_ft": 0.0});
        let option: ActionOption = serde_json::from_value(json!({
            "action": "nat20_core::action.misty_step", "name": "Misty Step",
            "option_id": "cast/misty_step/2", "targeting": "point", "max_targets": 0,
            "cost": {"action": 0, "bonus_action": 1, "movement_ft": 0, "reaction": 0},
            "range_ft": 30.0, "targets": [], "variants": [],
            "spots": [
                {"aim": {"kind": "creature", "handle": "maren"}, "distance_ft": 15.0, "point": at},
                {"aim": {"kind": "anchor", "anchor": "post"}, "distance_ft": 5.0, "point": at},
                {"aim": {"kind": "away"}, "distance_ft": 29.5, "point": at}
            ]
        }))
        .expect("an option");
        let lines = |language: Language| {
            let names = names(language);
            let talk = SeatTalk {
                words: Seat(language),
                names: &names,
                down: &[],
            };
            let items = option_items(&Handle("maren".into()), &option, talk, false);
            assert_eq!(items.len(), 1);
            items[0].next.clone().expect("a list of its own")
        };
        let labels =
            |next: &[Choice]| -> Vec<String> { next.iter().map(|c| c.label.clone()).collect() };
        let en = lines(Language::En);
        assert_eq!(
            labels(&en),
            [
                "Misty Step → away from your enemies",
                "Misty Step → post",
                "Misty Step → next to Maren",
            ]
        );
        assert!(matches!(
            &en[0].act,
            Some(ChoiceAct::Submit { decision }) if decision.aim == Some(Aim::Away)
        ));
        assert_eq!(
            labels(&lines(Language::Ru)),
            [
                "Туманный шаг → подальше от врагов",
                "Туманный шаг → post",
                "Туманный шаг → встать рядом: maren",
            ]
        );
    }

    /// A spell for friends opens on its caster, then on friends, and a foe comes last; the line that
    /// takes several at once never takes a foe (API-82, `contract/fixtures/cleric_combat.jsonl`).
    #[test]
    fn a_spell_for_friends_opens_on_its_caster() {
        let recorded = include_str!("../../../contract/fixtures/cleric_combat.jsonl")
            .lines()
            .map(|line| serde_json::from_str::<serde_json::Value>(line).expect("a fixture line"))
            .find(|line| line["request"]["cmd"] == "legal_actions")
            .expect("the Cleric's options");
        let options: Vec<ActionOption> =
            serde_json::from_value(recorded["response"]["result"]["options"].clone())
                .expect("options");
        let names = names(Language::En);
        let talk = SeatTalk {
            words: Seat(Language::En),
            names: &names,
            down: &[],
        };
        let opened = |id: &str| -> Vec<String> {
            let option = options
                .iter()
                .find(|o| o.option_id.0 == id)
                .expect("an option");
            let items = option_items(&Handle("maren".into()), option, talk, false);
            assert_eq!(items.len(), 1, "{id}");
            let next = items[0].next.clone().expect("a list of its own");
            next.into_iter().map(|c| c.label).collect()
        };
        assert_eq!(
            opened("cast/cure_wounds/1"),
            [
                "Cure Wounds → Maren",
                "Cure Wounds → Bren (walk)",
                "Cure Wounds → Goblin2 (walk)",
                "Cure Wounds → goblin (walk)",
            ]
        );
        assert_eq!(
            opened("cast/bless/1"),
            [
                "Bless → Maren, Bren",
                "Bless → Maren",
                "Bless → Bren",
                "Bless → Goblin2",
                "Bless → goblin",
            ]
        );
    }

    /// The Cleric's options beside Bren (`contract/fixtures/scene_deeds.jsonl`): the caster comes
    /// first by name, not by the feet, also when a friend is 0 feet away as she is from herself,
    /// which a scene file can still make of two creatures (a party coming in stands apart,
    /// API-123); and an attack spell with that friend for a target is no spell for friends.
    #[test]
    fn a_friend_in_the_same_place_is_not_the_caster() {
        let recorded = include_str!("../../../contract/fixtures/scene_deeds.jsonl")
            .lines()
            .map(|line| serde_json::from_str::<serde_json::Value>(line).expect("a fixture line"))
            .find(|line| {
                line["request"]["cmd"] == "legal_actions" && line["request"]["actor"] == "maren"
            })
            .expect("the Cleric's options");
        let options: Vec<ActionOption> =
            serde_json::from_value(recorded["response"]["result"]["options"].clone())
                .expect("options");
        let find = |id: &str| {
            options
                .iter()
                .find(|o| o.option_id.0 == id)
                .expect("an option")
        };
        let (maren, bren) = (Handle("maren".into()), Handle("bren".into()));
        let mut cure = find("cast/cure_wounds/1").clone();
        for target in &mut cure.targets {
            target.distance_ft = 0.0;
        }
        let cure = &cure;
        let first = |actor: &Handle| friends_first(actor, &cure.targets, &[])[0].handle.clone();
        assert_eq!((first(&maren), first(&bren)), (maren.clone(), bren.clone()));
        assert!(helps(&maren, cure));
        let mut bolt = cure.clone();
        bolt.targets.retain(|t| t.handle == bren);
        assert_eq!(bolt.targets[0].distance_ft, 0.0);
        assert!(!helps(&maren, &bolt));
        let listed = crate::view::format_options(&maren, &options, None, false, None);
        assert!(listed.contains("maren (self)"), "{listed}");
        assert!(listed.contains("bren 5 ft"), "{listed}");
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
            down: &[],
        };
        let options = [escape()];
        let actor = Handle("bren".into());
        let listing = Listing {
            actor: &actor,
            options: &options,
            can_end_turn: false,
            budget: None,
        };
        let mut choices = build_choices(&listing, None, true, None, talk, false);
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
                down: &[],
            };
            let items = option_items(&Handle("bren".into()), &pick_up, talk, false);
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
            down: &[],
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
