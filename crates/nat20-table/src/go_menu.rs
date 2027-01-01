//! The fight's "Go" pick (CON-111; nat20-app `docs/picture-book-design.md` §7.1, decision 37): the
//! player first says what the walk is for, then where. Built only from the human's own
//! `legal_actions` and state and from the place record's kinds, all things the human's character
//! perceives (Rule 3).
//!
//! A line says how the walk gets there this turn. What is too far is not a line but a note under
//! the list, except where a purpose has nothing nearer: then its nearest place is walked towards.
//! Distances are straight lines and "next to" means 5 ft away, so a crooked route can still stop
//! short; the engine walks it as far as it goes.

use indexmap::IndexMap;
use nat20_api_contract::{
    ActionOption, AnchorObserved, CreatureObserved, HealthBand, MoveTarget, PointFt, Side, State,
};
use nat20_seat_contract::{
    Choice, ChoiceAbout, ChoiceAct, ChoiceGo, ChoicePick, ChoiceTarget, GoPurpose, GoReach,
};

use crate::{
    choices::{Listing, SeatTalk, about_id, about_of, blank, numbered},
    pack::place::AnchorKind,
    words::Seat,
};

/// Creatures this near stand next to each other: a creature 5 ft away, or on the diagonal.
const NEXT_TO_FT: f64 = 7.5;
/// A creature this near an anchor stands "by" it.
const BY_FT: f64 = 15.0;
/// A foe this near a place is named on its line.
const HELD_FT: f64 = 10.0;

/// The purposes, in the order the first step lists them.
const PURPOSES: [GoPurpose; 6] = [
    GoPurpose::Foe,
    GoPurpose::Friend,
    GoPurpose::Thing,
    GoPurpose::Spot,
    GoPurpose::StepBack,
    GoPurpose::WayOut,
];

/// How far the human can walk this turn, and how much farther a Dash at this prompt would take
/// them.
struct Reach {
    movement_ft: f64,
    dash_ft: Option<f64>,
}

impl Reach {
    fn of(listing: &Listing<'_>, state: &State) -> Option<Self> {
        let budget = listing.budget?;
        let State::Player { me, .. } = state else {
            return None;
        };
        // A Dash adds the creature's Speed again (SRD 5.2.1, Dash), and each Dash this turn adds
        // it once more (core counts every Dash instance), so `me.speed_ft` is the Speed times one
        // plus the Dashes.
        let dashes = me.effects.iter().filter(|e| e.id == "dash").count();
        let speed = f64::round(f64::from(me.speed_ft) / (1 + dashes) as f64);
        Some(Self {
            movement_ft: f64::from(budget.movement_ft),
            dash_ft: option(listing, "dash").map(|_| speed),
        })
    }

    /// How a walk of `need_ft` gets there this turn; none when not even a Dash does.
    fn to(&self, need_ft: f64) -> Option<GoReach> {
        if self.movement_ft > 0.0 && need_ft <= self.movement_ft {
            Some(GoReach::OnFoot)
        } else if self
            .dash_ft
            .is_some_and(|dash| dash > 0.0 && need_ft <= self.movement_ft + dash)
        {
            Some(GoReach::Running)
        } else {
            None
        }
    }
}

/// Somewhere the human can walk to.
struct Spot {
    purpose: GoPurpose,
    /// How it reads: "goblin 1", "the woodpile".
    name: String,
    /// The line under it: where a creature stands, or the foe standing at a place.
    under: Option<String>,
    to: MoveTarget,
    target: Option<ChoiceTarget>,
    /// The walk to it, in feet.
    need_ft: f64,
    /// Whether the human stands there already.
    here: bool,
    /// Whether every standing foe is out of reach there.
    clear: bool,
}

/// The "Go" line and the picks under it; none when no walk is left this turn or nothing is there
/// to walk to. `kinds` is what the place record says each anchor is; an anchor it lacks is a
/// plain spot.
pub fn go_choice(
    listing: &Listing<'_>,
    state: &State,
    kinds: Option<&IndexMap<String, AnchorKind>>,
    talk: SeatTalk<'_>,
) -> Option<Choice> {
    let reach = Reach::of(listing, state)?;
    let spots = spots_of(state, kinds, talk);
    let menu = Menu {
        reach,
        dash: option(listing, "dash").map(|o| about_of(o, talk.names)),
        disengage: option(listing, "disengage")
            .filter(|_| foe_beside(state))
            .map(|o| about_of(o, talk.names)),
        words: talk.words,
    };
    let purposes: Vec<Choice> = PURPOSES
        .iter()
        .filter_map(|purpose| menu.purpose(*purpose, &spots))
        .collect();
    if purposes.is_empty() {
        return None;
    }
    Some(Choice {
        label: talk.words.move_menu().to_owned(),
        next: Some(numbered(purposes)),
        pick: Some(ChoicePick {
            title: talk.words.go_title().to_owned(),
            back: None,
            note: None,
        }),
        about: Some(about_id("move")),
        ..blank()
    })
}

fn option<'a>(listing: &Listing<'a>, id: &str) -> Option<&'a ActionOption> {
    listing.options.iter().find(|o| o.option_id.0 == id)
}

fn standing_foes(others: &[CreatureObserved]) -> impl Iterator<Item = &CreatureObserved> {
    others
        .iter()
        .filter(|c| c.side == Side::Hostile && c.health != HealthBand::Down)
}

/// Whether a standing foe is next to the human, so that walking away gives it a blow.
fn foe_beside(state: &State) -> bool {
    matches!(state, State::Player { others, .. }
        if standing_foes(others).any(|c| f64::from(c.distance_ft) <= NEXT_TO_FT))
}

fn apart(a: PointFt, b: PointFt) -> f64 {
    f64::from(a.x_ft - b.x_ft).hypot(f64::from(a.y_ft - b.y_ft))
}

/// Every creature and anchor the human can walk to, nearest first.
fn spots_of(
    state: &State,
    kinds: Option<&IndexMap<String, AnchorKind>>,
    talk: SeatTalk<'_>,
) -> Vec<Spot> {
    let State::Player {
        others, anchors, ..
    } = state
    else {
        return Vec::new();
    };
    let nearest_foe = |at: PointFt| {
        standing_foes(others)
            .map(|c| apart(c.position_ft, at))
            .fold(f64::INFINITY, f64::min)
    };
    let creatures = others
        .iter()
        // A fallen friend is still walked to: that is who the potion is for.
        .filter(|c| c.health != HealthBand::Down || c.side == Side::Party)
        .map(|c| {
            let name = talk.names.who(&c.handle.0);
            Spot {
                purpose: match c.side {
                    Side::Hostile => GoPurpose::Foe,
                    Side::Party => GoPurpose::Friend,
                    Side::Neutral => GoPurpose::Spot,
                },
                under: stands(c, anchors, talk),
                to: MoveTarget::Creature {
                    handle: c.handle.clone(),
                },
                target: Some(ChoiceTarget {
                    handle: c.handle.clone(),
                    side: c.side,
                    in_range: false,
                    name: Some(name.clone()),
                }),
                name,
                need_ft: (f64::from(c.distance_ft) - 5.0).max(0.0),
                here: f64::from(c.distance_ft) <= NEXT_TO_FT,
                // The human ends up anywhere around the friend, so the friend needs room.
                clear: nearest_foe(c.position_ft) > NEXT_TO_FT + 5.0,
            }
        });
    let places = anchors.iter().map(|a| {
        let held: Vec<_> = standing_foes(others)
            .filter(|c| apart(c.position_ft, a.position_ft) <= HELD_FT)
            .map(|c| c.handle.clone())
            .collect();
        Spot {
            purpose: match kinds.and_then(|kinds| kinds.get(&a.id)) {
                Some(AnchorKind::Prop) => GoPurpose::Thing,
                Some(AnchorKind::Door | AnchorKind::Edge) => GoPurpose::WayOut,
                Some(AnchorKind::Landmark) | None => GoPurpose::Spot,
            },
            name: talk.names.anchor(&a.id, &a.name),
            under: (!held.is_empty()).then(|| talk.words.held_by(&talk.names.list(&held))),
            to: MoveTarget::Anchor {
                anchor: a.id.clone(),
            },
            target: None,
            need_ft: f64::from(a.distance_ft),
            here: f64::from(a.distance_ft) <= 5.0,
            clear: nearest_foe(a.position_ft) > NEXT_TO_FT,
        }
    });
    let mut spots: Vec<Spot> = creatures.chain(places).collect();
    spots.sort_by(|a, b| {
        a.need_ft
            .total_cmp(&b.need_ft)
            .then_with(|| a.name.cmp(&b.name))
    });
    spots
}

/// Where a creature stands, by the nearest anchor, and whether it is down.
fn stands(
    creature: &CreatureObserved,
    anchors: &[AnchorObserved],
    talk: SeatTalk<'_>,
) -> Option<String> {
    let by = anchors
        .iter()
        .map(|a| (apart(a.position_ft, creature.position_ft), a))
        .filter(|(ft, _)| *ft <= BY_FT)
        .min_by(|(a, _), (b, _)| a.total_cmp(b))
        .map(|(_, a)| talk.words.stands_by(&talk.names.anchor(&a.id, &a.name)));
    let down = (creature.health == HealthBand::Down).then(|| talk.words.lies_down().to_owned());
    let parts: Vec<String> = down.into_iter().chain(by).collect();
    (!parts.is_empty()).then(|| parts.join(", "))
}

/// What every line of the pick needs to know of the turn.
struct Menu {
    reach: Reach,
    dash: Option<ChoiceAbout>,
    /// Disengage's own `about`, when a foe stands next to the human and the option is open.
    disengage: Option<ChoiceAbout>,
    words: Seat,
}

impl Menu {
    /// A purpose's line: a pick of its places, or the walk itself when it has one place.
    fn purpose(&self, purpose: GoPurpose, spots: &[Spot]) -> Option<Choice> {
        let w = self.words;
        let mut far: Vec<&Spot> = Vec::new();
        let mut near: Vec<(&Spot, GoReach)> = Vec::new();
        if purpose == GoPurpose::StepBack {
            self.disengage.as_ref()?;
            near.extend(
                spots
                    .iter()
                    .filter(|s| s.purpose != GoPurpose::Foe && s.clear && !s.here)
                    .filter(|s| self.reach.to(s.need_ft) == Some(GoReach::OnFoot))
                    .map(|s| (s, GoReach::OnFoot)),
            );
        } else {
            for spot in spots.iter().filter(|s| s.purpose == purpose && !s.here) {
                match self.reach.to(spot.need_ft) {
                    Some(reach) => near.push((spot, reach)),
                    None => far.push(spot),
                }
            }
            if near.is_empty() && !far.is_empty() && self.reach.movement_ft > 0.0 {
                near.push((far.remove(0), GoReach::PartWay));
            }
        }
        let no_strike = takes_action(self.disengage.as_ref());
        let name = w.go_purpose(purpose);
        if let [(spot, reach)] = near[..] {
            let under = match purpose {
                GoPurpose::StepBack => w.step_back_to(&spot.name, no_strike),
                _ => joined(&spot.name, spot.under.as_deref()),
            };
            let line = self.line(purpose, spot, reach);
            return Some(Choice {
                label: format!("{name}: {}", line.label),
                name: Some(name.to_owned()),
                go: line.go.map(|go| ChoiceGo {
                    under: Some(under),
                    ..go
                }),
                ..line
            });
        }
        if near.is_empty() {
            return None;
        }
        // A foe the human stands next to has no line, so the note says where it went.
        let beside: Vec<&Spot> = spots
            .iter()
            .filter(|s| purpose == GoPurpose::Foe && s.purpose == purpose && s.here)
            .collect();
        let under = match purpose {
            GoPurpose::Foe => w.next_to_foe(!beside.is_empty()).to_owned(),
            GoPurpose::Friend => w.next_to_friend().to_owned(),
            GoPurpose::StepBack => w.after_disengage(no_strike).to_owned(),
            _ => names(&near.iter().map(|(spot, _)| *spot).collect::<Vec<_>>()),
        };
        let lines = near
            .iter()
            .map(|(spot, reach)| self.line(purpose, spot, *reach))
            .collect();
        let notes = [
            (!beside.is_empty()).then(|| w.beside_you(&names(&beside))),
            (!far.is_empty()).then(|| w.too_far(&names(&far))),
        ];
        let notes: Vec<String> = notes.into_iter().flatten().collect();
        Some(Choice {
            label: format!("{name}: {under}"),
            name: Some(name.to_owned()),
            next: Some(numbered(lines)),
            about: Some(about_id("move")),
            pick: Some(ChoicePick {
                title: w.go_which(purpose).to_owned(),
                back: Some(w.go_back().to_owned()),
                note: (!notes.is_empty()).then(|| notes.join(" ")),
            }),
            go: Some(ChoiceGo {
                purpose,
                under: Some(under),
                reach: None,
                reach_line: None,
            }),
            ..blank()
        })
    }

    /// One place's line, with the command it sends.
    fn line(&self, purpose: GoPurpose, spot: &Spot, reach: GoReach) -> Choice {
        let to = spot.to.clone();
        let (act, about) = match (purpose, reach) {
            (GoPurpose::StepBack, _) => (
                ChoiceAct::DisengageMove { to },
                self.disengage.clone().unwrap_or_else(|| about_id("move")),
            ),
            (_, GoReach::Running) => (
                ChoiceAct::DashMove { to },
                self.dash.clone().unwrap_or_else(|| about_id("move")),
            ),
            _ => (ChoiceAct::Move { to }, about_id("move")),
        };
        let reach_line = self
            .words
            .reach_line(reach, takes_action(self.dash.as_ref()));
        Choice {
            label: format!(
                "{} ({reach_line})",
                joined(&spot.name, spot.under.as_deref())
            ),
            name: Some(spot.name.clone()),
            act: Some(act),
            target: spot.target.clone(),
            about: Some(about),
            go: Some(ChoiceGo {
                purpose,
                under: spot.under.clone(),
                reach: Some(reach),
                reach_line: Some(reach_line.to_owned()),
            }),
            ..blank()
        }
    }
}

/// Whether an option spends the action a strike needs, rather than a Bonus Action or nothing.
fn takes_action(about: Option<&ChoiceAbout>) -> bool {
    about
        .and_then(|a| a.cost.as_ref())
        .is_none_or(|cost| cost.action > 0)
}

fn names(spots: &[&Spot]) -> String {
    let names: Vec<&str> = spots.iter().map(|s| s.name.as_str()).collect();
    names.join(", ")
}

fn joined(name: &str, under: Option<&str>) -> String {
    under.map_or_else(|| name.to_owned(), |under| format!("{name}, {under}"))
}

#[cfg(test)]
mod tests {
    use nat20_api_contract::TurnBudget;
    use nat20_seat_contract::Language;
    use serde_json::{Value, json};

    use super::*;
    use crate::seat_lines::{PeopleBook, SeatNames};

    fn at(x: f64, y: f64) -> Value {
        json!({"x_ft": x, "y_ft": y, "z_ft": 0.0})
    }

    /// A creature the human at (0, 0) sees.
    fn creature(handle: &str, side: &str, x: f64, y: f64) -> Value {
        json!({"handle": handle, "name": handle, "side": side, "position_ft": at(x, y),
            "distance_ft": x.hypot(y), "health": "unhurt", "conditions": []})
    }

    fn anchor(id: &str, name: &str, x: f64, y: f64) -> Value {
        json!({"id": id, "name": name, "position_ft": at(x, y), "distance_ft": x.hypot(y)})
    }

    fn state(others: &[Value], anchors: &[Value]) -> State {
        serde_json::from_value(json!({
            "view": "player", "viewer": "bren", "mode": "combat", "round": 1,
            "initiative": ["bren"],
            "me": {"handle": "bren", "name": "Bren", "side": "party", "position_ft": at(0.0, 0.0),
                "hp": 20, "hp_max": 20, "temp_hp": 0, "ac": 19, "speed_ft": 30, "conditions": [],
                "exhaustion": 0, "life_state": "conscious", "health": "unhurt", "effects": []},
            "others": others, "anchors": anchors,
        }))
        .expect("a state")
    }

    /// An option of the turn, for an action or a Bonus Action.
    fn opt(id: &str, action: u8) -> ActionOption {
        serde_json::from_value(json!({
            "option_id": id, "action": id, "name": id, "targeting": "self", "max_targets": 0,
            "targets": [], "variants": [],
            "cost": {"action": action, "bonus_action": 1 - action, "movement_ft": 0, "reaction": 0},
        }))
        .expect("an option")
    }

    struct Turn {
        language: Language,
        movement_ft: u32,
        options: Vec<ActionOption>,
    }

    impl Turn {
        /// A fresh turn: 30 ft to walk, Dash and Disengage for the action.
        fn fresh(language: Language) -> Self {
            Self {
                language,
                movement_ft: 30,
                options: vec![opt("dash", 1), opt("disengage", 1)],
            }
        }

        fn go(&self, state: &State, kinds: &[(&str, AnchorKind)]) -> Option<Choice> {
            let budget: TurnBudget = serde_json::from_value(json!({
                "action": 1, "bonus_action": 1, "reaction": 1, "movement_ft": self.movement_ft,
                "speed_ft": 30,
            }))
            .expect("a budget");
            let listing = Listing {
                actor: &nat20_api_contract::Handle("kit".into()),
                options: &self.options,
                can_end_turn: true,
                budget: Some(&budget),
            };
            let names = SeatNames::new(self.language, Vec::new(), PeopleBook::default());
            let talk = SeatTalk {
                words: Seat(self.language),
                names: &names,
                down: &[],
            };
            let kinds = kinds.iter().map(|(id, k)| (id.to_string(), *k)).collect();
            go_choice(&listing, state, Some(&kinds), talk)
        }
    }

    /// The lines of a pick, as they read.
    fn labels(choice: &Choice) -> Vec<&str> {
        let next = choice.next.as_deref().unwrap_or_default();
        next.iter().map(|c| c.label.as_str()).collect()
    }

    /// The pick a purpose opens.
    fn step(go: &Choice, purpose: GoPurpose) -> &Choice {
        go.next
            .iter()
            .flatten()
            .find(|c| c.go.as_ref().is_some_and(|go| go.purpose == purpose))
            .expect("the purpose")
    }

    /// Each foe has one line with how the walk gets there; the one a Dash can't reach is named
    /// under the list instead.
    #[test]
    fn a_foe_has_one_line_and_the_far_one_a_note() {
        let seen = state(
            &[
                creature("goblin_1", "hostile", 20.0, 0.0),
                creature("goblin_2", "hostile", 50.0, 0.0),
                creature("goblin_3", "hostile", 90.0, 0.0),
            ],
            &[anchor("woodpile", "the woodpile", 25.0, 0.0)],
        );
        let kinds = [("woodpile", AnchorKind::Prop)];
        let go = Turn::fresh(Language::En).go(&seen, &kinds).expect("Go");
        let foes = step(&go, GoPurpose::Foe);
        assert_eq!(
            labels(foes),
            [
                "goblin 1, by the woodpile (on foot)",
                "goblin 2 (running: no strike this turn)",
            ]
        );
        let pick = foes.pick.as_ref().expect("a head");
        assert_eq!(pick.title, "Which one?");
        assert_eq!(pick.back.as_deref(), Some("What for"));
        assert_eq!(pick.note.as_deref(), Some("Too far this turn: goblin 3."));

        let go = Turn::fresh(Language::Ru).go(&seen, &kinds).expect("Go");
        let foes = step(&go, GoPurpose::Foe);
        assert_eq!(foes.name.as_deref(), Some("К врагу"));
        assert_eq!(labels(foes)[1], "гоблин 2 (бегом, без удара)");
        assert_eq!(
            foes.pick.as_ref().and_then(|p| p.note.as_deref()),
            Some("В этот ход не дойти: гоблин 3.")
        );
    }

    /// A foe next to the human has no line, and the note says so rather than leave it missing.
    #[test]
    fn a_foe_beside_the_human_is_named_under_the_list() {
        let seen = state(
            &[
                creature("goblin_1", "hostile", 5.0, 0.0),
                creature("goblin_2", "hostile", 20.0, 0.0),
                creature("goblin_3", "hostile", 25.0, 0.0),
                creature("goblin_4", "hostile", 90.0, 0.0),
            ],
            &[],
        );
        let go = Turn::fresh(Language::En).go(&seen, &[]).expect("Go");
        let foes = step(&go, GoPurpose::Foe);
        assert_eq!(foes.label, "At a foe: walk up to another one");
        assert_eq!(labels(foes), ["goblin 2 (on foot)", "goblin 3 (on foot)"]);
        assert_eq!(
            foes.pick.as_ref().and_then(|p| p.note.as_deref()),
            Some("Next to you already: goblin 1. Too far this turn: goblin 4.")
        );
    }

    /// A purpose with one place walks there from the first step; with nothing in reach it walks
    /// towards the nearest.
    #[test]
    fn one_place_goes_at_once_and_a_far_one_part_of_the_way() {
        let near = state(&[creature("goblin_1", "hostile", 20.0, 0.0)], &[]);
        let go = Turn::fresh(Language::En).go(&near, &[]).expect("Go");
        assert_eq!(labels(&go), ["At a foe: goblin 1 (on foot)"]);
        let line = step(&go, GoPurpose::Foe);
        assert!(matches!(line.act, Some(ChoiceAct::Move { .. })));
        assert!(line.next.is_none());

        let far = state(
            &[
                creature("goblin_1", "hostile", 90.0, 0.0),
                creature("goblin_2", "hostile", 95.0, 0.0),
            ],
            &[],
        );
        let go = Turn::fresh(Language::En).go(&far, &[]).expect("Go");
        assert_eq!(labels(&go), ["At a foe: goblin 1 (part of the way)"]);
    }

    /// With the movement spent only a Dash still goes anywhere, and with neither there is no Go.
    #[test]
    fn no_walk_left_means_no_go() {
        let seen = state(&[creature("goblin_1", "hostile", 20.0, 0.0)], &[]);
        let mut turn = Turn::fresh(Language::En);
        turn.movement_ft = 0;
        let go = turn.go(&seen, &[]).expect("Go");
        assert_eq!(
            labels(&go),
            ["At a foe: goblin 1 (running: no strike this turn)"]
        );
        // A Dash for a Bonus Action leaves the strike.
        turn.options = vec![opt("dash", 0)];
        let go = turn.go(&seen, &[]).expect("Go");
        assert_eq!(labels(&go), ["At a foe: goblin 1 (running)"]);
        turn.options.clear();
        assert_eq!(turn.go(&seen, &[]), None);
    }

    /// Stepping back is offered only next to a standing foe, on foot, and only to places out of
    /// every foe's reach.
    #[test]
    fn stepping_back_goes_only_where_no_foe_reaches() {
        let places = [
            anchor("trough", "the water trough", 20.0, 0.0),
            anchor("kennel", "the kennel", 0.0, 25.0),
            anchor("wheel", "the mill wheel", 45.0, 0.0),
            anchor("gate", "the yard gate", -25.0, 0.0),
        ];
        let kinds = [
            ("trough", AnchorKind::Prop),
            ("kennel", AnchorKind::Prop),
            ("wheel", AnchorKind::Prop),
            ("gate", AnchorKind::Door),
        ];
        let wolf = creature("wolf", "hostile", 0.0, 28.0);
        let beside = state(
            &[creature("goblin", "hostile", 5.0, 0.0), wolf.clone()],
            &places,
        );
        let turn = Turn::fresh(Language::En);
        let go = turn.go(&beside, &kinds).expect("Go");
        let back = step(&go, GoPurpose::StepBack);
        assert_eq!(
            labels(back),
            ["the water trough (on foot)", "the yard gate (on foot)"]
        );
        assert_eq!(
            back.go.as_ref().and_then(|g| g.under.as_deref()),
            Some("but no strike this turn")
        );
        for line in back.next.iter().flatten() {
            assert!(matches!(line.act, Some(ChoiceAct::DisengageMove { .. })));
        }
        let steps_back = |go: &Choice| {
            go.next.iter().flatten().any(|c| {
                c.go.as_ref()
                    .is_some_and(|g| g.purpose == GoPurpose::StepBack)
            })
        };
        let alone = turn.go(&state(&[wolf], &places), &kinds).expect("Go");
        assert!(!steps_back(&alone), "no foe beside the human");
        let mut spent = Turn::fresh(Language::En);
        spent.options.clear();
        let spent = spent.go(&beside, &kinds).expect("Go");
        assert!(!steps_back(&spent), "the action is spent");
    }

    /// A fallen friend is still walked to and a fallen foe is not; a neutral and a landmark are
    /// "somewhere else"; the place the human stands at is left out.
    #[test]
    fn who_and_what_belongs_to_which_purpose() {
        let mut friend = creature("torva", "party", 20.0, 0.0);
        friend["health"] = json!("down");
        let mut foe = creature("goblin", "hostile", 15.0, 0.0);
        foe["health"] = json!("down");
        let seen = state(
            &[friend, foe, creature("osric", "neutral", 0.0, 20.0)],
            &[
                anchor("here", "the well", 2.0, 0.0),
                anchor("wagon", "by the wagon", 22.0, 0.0),
            ],
        );
        let go = Turn::fresh(Language::En)
            .go(
                &seen,
                &[("here", AnchorKind::Prop), ("wagon", AnchorKind::Landmark)],
            )
            .expect("Go");
        assert_eq!(
            labels(&go),
            [
                "Beside a friend: Torva, down, by the wagon (on foot)",
                "Somewhere else: Osric, by the wagon",
            ]
        );
    }
}
