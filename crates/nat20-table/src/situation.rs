//! The situation panel's data (AGT-36) and who the human's character knows by name (AGT-107;
//! TS `game/src/table/situation.ts` and `peopleOf` in `game/src/ui/people.ts`, CON-53): what the
//! human's character perceives, made from the human's own `get_state` and `legal_actions`, both
//! projected for the human's viewer (Rule 3). Nothing here comes from the DM's view or the
//! scenario, so the panel can't show anything `/where`, `/options` and `/sheet` don't.

use std::collections::{HashMap, HashSet};

use nat20_api_contract::{
    ActionOption, CreatureObserved, Handle, HealthBand, Mode, NpcKnown, Side, State, WorldPlayer,
};
use nat20_seat_contract::{
    Language, Person, PersonState, Situation, SituationCreature, SituationMe, SituationMode,
    SituationRoad,
};

use crate::beasts;
use crate::people::PeopleMet;
use crate::seat_lines::{PeopleBook, SeatNames, line_key};
use crate::view::{MapForm, caravan_at, day_line, feet, map_lines};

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
    met: &PeopleMet,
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
    let creatures = creatures_by_side(others, &reach, names.language);
    let down: Vec<Handle> = others
        .iter()
        .filter(|c| fallen(c))
        .map(|c| c.handle.clone())
        .collect();
    let combat = *mode == Mode::Combat;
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
            form: me.form.as_ref().map(|f| beasts::name(f, names.language)),
            effects: me.effects.iter().map(|e| e.name.clone()).collect(),
        },
        road: world.as_ref().map(|w| road_of(w, &me.handle, &creatures)),
        creatures,
        down,
        shown: None,
        people: None,
        concentration_name: None,
    };
    // A Russian seat shows its own names over the engine's English ones: a creature's, a spell's.
    if names.language == Language::Ru {
        let seen = std::iter::once(&me.handle)
            .chain(others.iter().map(|c| &c.handle))
            .chain(initiative);
        situation.shown = Some(seen.map(|h| (h.0.clone(), names.person(&h.0))).collect());
        situation.concentration_name = me
            .concentration
            .as_ref()
            .map(|c| names.thing(&c.spell, &c.spell));
    }
    let people = people_of(state, names, met);
    if !people.is_empty() {
        situation.people = Some(people);
    }
    Some(situation)
}

/// The creatures still in it: foes, then the party, then the rest, the nearest first.
fn creatures_by_side(
    others: &[CreatureObserved],
    reach: &HashSet<&Handle>,
    language: Language,
) -> Vec<SituationCreature> {
    let mut creatures: Vec<SituationCreature> = others
        .iter()
        .filter(|c| !fallen(c))
        .map(|c| SituationCreature {
            handle: c.handle.clone(),
            name: c.name.clone(),
            side: c.side,
            health: c.health,
            conditions: c.conditions.clone(),
            form: c.form.as_ref().map(|f| beasts::name(f, language)),
            distance_ft: feet(c.distance_ft) as f64,
            kind: None,
            in_reach: reach.contains(&c.handle),
        })
        .collect();
    creatures.sort_by(|a, b| {
        side_order(a.side)
            .cmp(&side_order(b.side))
            .then(a.distance_ft.total_cmp(&b.distance_ft))
            .then_with(|| str::cmp(&a.handle.0, &b.handle.0))
    });
    creatures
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
    let day = day_line(world);
    SituationRoad {
        at: format!("{day} · {}{ahead}", caravan_at(world)),
        day,
        map: map_lines(world, MapForm::Pane),
        scout,
    }
}

/// Everyone the viewer knows, in the order the `/кто` lists show them: companions, then the
/// people met and heard of in the world file's order (TS `peopleOf`; `book` is the one `names`
/// carries).
pub fn people_of(state: &State, names: &SeatNames, met: &PeopleMet) -> Vec<Person> {
    let State::Player {
        me, others, world, ..
    } = state
    else {
        return Vec::new();
    };
    let known = Known {
        names,
        book: &names.people,
        in_scene: others
            .iter()
            .map(|c| (c.handle.0.as_str(), c.health))
            .collect(),
    };
    let mut out = known.companions(&me.handle);
    if let Some(world) = world {
        out.extend(known.met(world));
    }
    let listed: HashSet<String> = out.iter().map(|p| p.id.clone()).collect();
    if let Some(world) = world {
        out.extend(known.placed(&listed));
        out.extend(world.heard.iter().map(|n| {
            Person {
                name: known.name(&n.id, &n.names, Some(&n.name)),
                forms: n.names.clone(),
                heard: n
                    .heard
                    .as_deref()
                    .filter(|h| !h.is_empty())
                    .map(|h| known.line(&n.id, h)),
                ..nobody(&n.id, PersonState::Heard)
            }
        }));
        out.extend(met.listed_made_up(names, others));
    } else {
        // No world keeps whom the party met, so the table's own record does.
        out.extend(met.listed(names, others));
    }
    out
}

/// A person of whom nothing but the id is told yet.
fn nobody(id: &str, state: PersonState) -> Person {
    Person {
        id: id.to_owned(),
        name: String::new(),
        forms: Vec::new(),
        state,
        look: None,
        heard: None,
        remembers: Vec::new(),
        health: None,
        last_seen: None,
        in_scene: None,
    }
}

/// What the people's names and lines are read from.
struct Known<'a> {
    names: &'a SeatNames,
    book: &'a PeopleBook,
    in_scene: HashMap<&'a str, HealthBand>,
}

impl Known<'_> {
    fn ru(&self) -> bool {
        self.names.language == Language::Ru
    }

    /// The run-language line by person and line (0067): two people can share an English line.
    fn line(&self, id: &str, en: &str) -> String {
        let ru = self
            .ru()
            .then(|| self.book.lines.get(&line_key(id, en)).cloned());
        ru.flatten().unwrap_or_else(|| en.to_owned())
    }

    /// The seat's name for a person: its first form in English, else `known`, else the seat's.
    fn name(&self, id: &str, forms: &[String], known: Option<&str>) -> String {
        if self.ru() {
            return self.names.who(id);
        }
        forms
            .first()
            .cloned()
            .unwrap_or_else(|| known.map_or_else(|| self.names.person(id), str::to_owned))
    }

    /// The party but the viewer.
    fn companions(&self, me: &Handle) -> Vec<Person> {
        let others = self.book.party.iter().filter(|p| p.handle != me.0);
        others
            .map(|p| {
                let look_ru = p.look_ru.as_ref().filter(|_| self.ru());
                let look = look_ru.or(p.look.as_ref()).cloned();
                let health = self.in_scene.get(p.handle.as_str()).copied();
                Person {
                    name: self.name(&p.handle, &p.names, None),
                    forms: p.names.clone(),
                    look: look.filter(|l| !l.is_empty()),
                    health,
                    in_scene: health.map(|_| true),
                    ..nobody(&p.handle, PersonState::Companion)
                }
            })
            .collect()
    }

    /// The people of the world the party has met.
    fn met(&self, world: &WorldPlayer) -> Vec<Person> {
        world.npcs.iter().map(|n| self.met_one(world, n)).collect()
    }

    fn met_one(&self, world: &WorldPlayer, n: &NpcKnown) -> Person {
        let health = self.in_scene.get(n.id.as_str()).copied();
        let state = match health {
            _ if !n.alive => PersonState::Dead,
            Some(HealthBand::Down) => PersonState::Unconscious,
            Some(_) => PersonState::Here,
            None => PersonState::Elsewhere,
        };
        // The pack's forms of a person the world also knows (the reeve's «староста»), beside the
        // world's. The last of an id, as a map built from the list keeps it.
        let pack = self.book.npcs.iter().rfind(|p| p.id == n.id);
        let mut forms: Vec<String> = Vec::new();
        for f in n
            .names
            .iter()
            .chain(pack.into_iter().flat_map(|p| &p.names))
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
                let place = world.places.iter().find(|p| p.id == seen);
                self.names.place(seen, place.map(|p| p.name.as_str()))
            });
        Person {
            name: self.name(&n.id, &n.names, Some(&n.name)),
            forms,
            look: n
                .look
                .as_deref()
                .filter(|l| !l.is_empty())
                .map(|l| self.line(&n.id, l)),
            // None on a dead person's card (rule N6).
            remembers: if n.alive {
                n.remembers.iter().map(|r| self.line(&n.id, r)).collect()
            } else {
                Vec::new()
            },
            health: health.filter(|_| n.alive),
            last_seen,
            in_scene: health.map(|_| true),
            ..nobody(&n.id, state)
        }
    }

    /// The pack's own NPCs a scene places (the Silent Mill's reeve and miller): here while they
    /// stand in the scene, as the engine has them; the world's own are `listed` already.
    fn placed(&self, listed: &HashSet<String>) -> Vec<Person> {
        let own = self.book.npcs.iter();
        let own = own.filter(|n| !n.made_up && !listed.contains(&n.id));
        own.filter_map(|n| {
            let health = self.in_scene.get(n.id.as_str()).copied()?;
            let state = if health == HealthBand::Down {
                PersonState::Unconscious
            } else {
                PersonState::Here
            };
            Some(Person {
                name: self.name(&n.id, &n.names, None),
                forms: n.names.clone(),
                health: Some(health),
                in_scene: Some(true),
                ..nobody(&n.id, state)
            })
        })
        .collect()
    }
}
