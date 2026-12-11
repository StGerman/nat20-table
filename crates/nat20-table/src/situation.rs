//! The situation panel's data (AGT-36) and who the human's character knows by name (AGT-107;
//! TS `game/src/table/situation.ts` and `peopleOf` in `game/src/ui/people.ts`, CON-53): what the
//! human's character perceives, made from the human's own `get_state` and `legal_actions`, both
//! projected for the human's viewer (Rule 3). Nothing here comes from the DM's view or the
//! scenario, so the panel can't show anything `/where`, `/options` and `/sheet` don't.

use std::collections::{BTreeMap, HashMap, HashSet};

use nat20_api_contract::{
    ActionOption, CreatureObserved, Handle, HealthBand, Side, State, WorldPlayer, WorldPosition,
};
use nat20_seat_contract::{
    Language, Person, PersonState, Situation, SituationCreature, SituationMe, SituationMode,
    SituationRoad,
};

use crate::js;
use crate::seat_lines::{PeopleBook, SeatNames, line_key, watch_ru};
use crate::seat_views::map_lines_ru;
use crate::view::{MapForm, caravan_at, day_line, feet, map_lines};
use crate::words::{plural, titled};

fn side_order(side: Side) -> u8 {
    match side {
        Side::Hostile => 0,
        Side::Party => 1,
        Side::Neutral => 2,
    }
}

/// A foe or a bystander at 0 Hit Points is out of the fight; a fallen ally is still the party's
/// business (death saves, a potion), so it keeps its row.
fn fallen(c: &CreatureObserved) -> bool {
    c.health == HealthBand::Down && c.side != Side::Party
}

/// The panel's data from the human's player-view state, or `None` for a DM view. `turn` is whose
/// action prompt is open (the loop's `awaiting`); `options`, the human's own listing on their
/// turn, marks who is in reach (TS `situationOf`).
pub fn situation_of(
    state: &State,
    turn: Option<&Handle>,
    options: Option<&[ActionOption]>,
    names: &SeatNames,
) -> Option<Situation> {
    let State::Player {
        mode,
        round,
        initiative,
        me,
        others,
        world,
        ..
    } = state
    else {
        return None;
    };
    let listed = options.filter(|_| turn == Some(&me.handle));
    let reach: HashSet<&Handle> = listed
        .into_iter()
        .flatten()
        .flat_map(|o| o.targets.iter().filter(|t| t.in_range).map(|t| &t.handle))
        .collect();
    let mut creatures: Vec<SituationCreature> = others
        .iter()
        .filter(|c| !fallen(c))
        .map(|c| SituationCreature {
            handle: c.handle.clone(),
            name: c.name.clone(),
            side: c.side,
            health: c.health,
            conditions: c.conditions.clone(),
            distance_ft: feet(c.distance_ft) as f64,
            kind: None,
            in_reach: reach.contains(&c.handle),
        })
        .collect();
    creatures.sort_by(|a, b| {
        side_order(a.side)
            .cmp(&side_order(b.side))
            .then(a.distance_ft.total_cmp(&b.distance_ft))
            .then_with(|| js::locale_cmp(&a.handle.0, &b.handle.0))
    });
    let down: Vec<Handle> = others
        .iter()
        .filter(|c| fallen(c))
        .map(|c| c.handle.clone())
        .collect();
    let combat = crate::view::wire(mode) == "combat";
    let out: HashSet<&Handle> = down.iter().collect();
    let order: Vec<&Handle> = initiative.iter().filter(|h| !out.contains(h)).collect();
    let at = turn.and_then(|t| order.iter().position(|h| *h == t));
    let after: Vec<Handle> = at.map_or_else(Vec::new, |at| {
        order[at + 1..]
            .iter()
            .chain(&order[..at])
            .map(|h| (*h).clone())
            .collect()
    });
    let mine = after.iter().position(|h| h == &me.handle);
    let turn = turn.filter(|_| combat);
    let mut situation = Situation {
        mode: if combat {
            SituationMode::Combat
        } else {
            SituationMode::Explore
        },
        round: round.filter(|_| combat),
        turn: turn.cloned(),
        up_in: turn
            .filter(|t| **t != me.handle)
            .and(mine)
            .map(|m| m as u32 + 1),
        next: if combat { after } else { Vec::new() },
        me: SituationMe {
            handle: me.handle.clone(),
            name: me.name.clone(),
            kind: None,
            hp: me.hp as i32,
            hp_max: me.hp_max as i32,
            temp_hp: me.temp_hp as i32,
            conditions: me.conditions.clone(),
            life_state: me.life_state,
            concentration: me.concentration.as_ref().map(|c| c.spell.clone()),
            effects: me.effects.iter().map(|e| e.name.clone()).collect(),
        },
        road: world.as_ref().map(|w| road_of(w, &me.handle, &creatures)),
        creatures,
        down,
        shown: None,
        people: None,
        concentration_name: None,
    };
    let people = people_of(state, names, &names.people);
    if !people.is_empty() {
        situation.people = Some(people);
    }
    if names.language == Language::Ru {
        russian(&mut situation, state, names);
    }
    Some(situation)
}

// DEPRECATED(CON-56): drop: Russian views (F08 dropped by Stas, 2026-12-11).
/// The same situation at a Russian seat (AGT-98): names as the seat says them, effects and the
/// concentration spell in Russian, and the road's day and place in Russian words.
fn russian(situation: &mut Situation, state: &State, names: &SeatNames) {
    let State::Player {
        initiative,
        me,
        world,
        ..
    } = state
    else {
        return;
    };
    let handles = std::iter::once(&situation.me.handle)
        .chain(situation.creatures.iter().map(|c| &c.handle))
        .chain(&situation.down)
        .chain(initiative);
    let shown: BTreeMap<String, String> =
        handles.map(|h| (h.0.clone(), names.person(&h.0))).collect();
    let named = |h: &Handle| shown.get(&h.0).cloned().unwrap_or_default();
    situation.me.kind = Some(std::mem::replace(&mut situation.me.name, named(&me.handle)));
    situation.me.effects = me
        .effects
        .iter()
        .map(|e| names.thing(&e.id, &e.name))
        .collect();
    for c in &mut situation.creatures {
        c.kind = Some(std::mem::replace(&mut c.name, named(&c.handle)));
    }
    if let Some(c) = &me.concentration {
        situation.concentration_name = Some(names.thing(&c.spell, &titled(&c.spell)));
    }
    if let (Some(world), Some(road)) = (world, situation.road.as_mut()) {
        let scout = world.scout.as_ref().map(|s| {
            if *s == me.handle {
                "ты идёшь впереди".to_owned()
            } else {
                format!("{} идёт впереди", names.person(&s.0))
            }
        });
        let day = format!("День {}, {}", world.clock.day, watch_ru(world.clock.watch));
        let at = match &world.at {
            WorldPosition::At { place } => names.place(place, None),
            WorldPosition::OnRoad { miles_left, .. } => format!(
                "в пути, до конца дороги {}",
                plural((*miles_left).into(), "миля", "мили", "миль")
            ),
        };
        let scout = scout.map_or(String::new(), |s| format!(" · {s}"));
        road.at = format!("{day} · {at}{scout}");
        road.day = day;
        road.map = map_lines_ru(world, names, MapForm::Pane);
    }
    situation.shown = Some(shown);
}

/// The bar's road: the day, where the caravan is, and who walks ahead as the scout (AGT-90), in
/// English like every panel line: "Day 1, morning · Vale Town · Maren walks ahead".
fn road_of(world: &WorldPlayer, me: &Handle, creatures: &[SituationCreature]) -> SituationRoad {
    let scout = world.scout.as_ref().map(|s| {
        if s == me {
            "you".to_owned()
        } else {
            creatures
                .iter()
                .find(|c| &c.handle == s)
                .map_or_else(|| s.0.clone(), |c| c.name.clone())
        }
    });
    let ahead = match scout.as_deref() {
        None => String::new(),
        Some("you") => " · you walk ahead".into(),
        Some(name) => format!(" · {name} walks ahead"),
    };
    SituationRoad {
        at: format!("{} · {}{ahead}", day_line(world), caravan_at(world)),
        day: day_line(world),
        map: map_lines(world, MapForm::Pane),
        scout,
    }
}

/// Everyone the viewer knows, in the order the `/кто` lists show them: companions, then the
/// people met and heard of in the world file's order (TS `peopleOf`; `book` is the one `names`
/// carries).
pub fn people_of(state: &State, names: &SeatNames, book: &PeopleBook) -> Vec<Person> {
    let State::Player {
        me, others, world, ..
    } = state
    else {
        return Vec::new();
    };
    let ru = names.language == Language::Ru;
    // The run-language line by person and line (0067): two people can share an English line.
    let line = |id: &str, en: &str| {
        if ru {
            book.lines
                .get(&line_key(id, en))
                .cloned()
                .unwrap_or_else(|| en.to_owned())
        } else {
            en.to_owned()
        }
    };
    let in_scene: HashMap<&str, HealthBand> = others
        .iter()
        .map(|c| (c.handle.0.as_str(), c.health))
        .collect();
    let mut out: Vec<Person> = Vec::new();
    for p in &book.party {
        if p.handle == me.handle.0 {
            continue;
        }
        let look = if ru {
            p.look_ru.clone().or_else(|| p.look.clone())
        } else {
            p.look.clone()
        };
        let health = in_scene.get(p.handle.as_str()).copied();
        out.push(Person {
            id: p.handle.clone(),
            name: if ru {
                names.who(&p.handle)
            } else {
                p.names
                    .first()
                    .cloned()
                    .unwrap_or_else(|| names.person(&p.handle))
            },
            forms: p.names.clone(),
            state: PersonState::Companion,
            look: look.filter(|l| !l.is_empty()),
            heard: None,
            remembers: Vec::new(),
            health,
            last_seen: None,
            in_scene: health.map(|_| true),
        });
    }
    // The pack's forms of a person the world also knows (the reeve's «староста»), beside the world's.
    let pack_forms: HashMap<&str, &Vec<String>> = book
        .npcs
        .iter()
        .map(|n| (n.id.as_str(), &n.names))
        .collect();
    let empty = Vec::new();
    for n in world.as_ref().map_or(&empty, |w| &w.npcs) {
        let health = in_scene.get(n.id.as_str()).copied();
        let state = if !n.alive {
            PersonState::Dead
        } else if health == Some(HealthBand::Down) {
            PersonState::Unconscious
        } else if health.is_some() {
            PersonState::Here
        } else {
            PersonState::Elsewhere
        };
        let mut forms: Vec<String> = Vec::new();
        for f in n
            .names
            .iter()
            .chain(pack_forms.get(n.id.as_str()).copied().into_iter().flatten())
        {
            if !forms.contains(f) {
                forms.push(f.clone());
            }
        }
        let last_seen = n
            .last_seen
            .as_deref()
            .filter(|s| !s.is_empty())
            .filter(|_| !matches!(state, PersonState::Here | PersonState::Unconscious))
            .map(|seen| {
                let known = world
                    .as_ref()
                    .and_then(|w| w.places.iter().find(|p| p.id == seen))
                    .map(|p| p.name.as_str());
                names.place(seen, known)
            });
        out.push(Person {
            id: n.id.clone(),
            name: if ru {
                names.who(&n.id)
            } else {
                n.names.first().cloned().unwrap_or_else(|| n.name.clone())
            },
            forms,
            state,
            look: n
                .look
                .as_deref()
                .filter(|l| !l.is_empty())
                .map(|l| line(&n.id, l)),
            heard: None,
            // None on a dead person's card (rule N6).
            remembers: if n.alive {
                n.remembers.iter().map(|r| line(&n.id, r)).collect()
            } else {
                Vec::new()
            },
            health: health.filter(|_| n.alive),
            last_seen,
            in_scene: health.map(|_| true),
        });
    }
    // The pack's own NPCs a scene places (the Silent Mill's reeve and miller): here while they
    // stand in the scene, as the engine has them; the world's NPCs above are already listed.
    let listed: HashSet<String> = out.iter().map(|p| p.id.clone()).collect();
    for n in &book.npcs {
        let Some(health) = in_scene.get(n.id.as_str()).copied() else {
            continue;
        };
        if listed.contains(&n.id) {
            continue;
        }
        out.push(Person {
            id: n.id.clone(),
            name: if ru {
                names.who(&n.id)
            } else {
                n.names
                    .first()
                    .cloned()
                    .unwrap_or_else(|| names.person(&n.id))
            },
            forms: n.names.clone(),
            state: if health == HealthBand::Down {
                PersonState::Unconscious
            } else {
                PersonState::Here
            },
            look: None,
            heard: None,
            remembers: Vec::new(),
            health: Some(health),
            last_seen: None,
            in_scene: Some(true),
        });
    }
    let heard = world.as_ref().map_or(&[][..], |w| w.heard.as_slice());
    for n in heard {
        out.push(Person {
            id: n.id.clone(),
            name: if ru {
                names.who(&n.id)
            } else {
                n.names.first().cloned().unwrap_or_else(|| n.name.clone())
            },
            forms: n.names.clone(),
            state: PersonState::Heard,
            look: None,
            heard: n
                .heard
                .as_deref()
                .filter(|h| !h.is_empty())
                .map(|h| line(&n.id, h)),
            remembers: Vec::new(),
            health: None,
            last_seen: None,
            in_scene: None,
        });
    }
    out
}
