//! The only place that turns full state into a view (CLAUDE.md Rule 3, contract/protocol.md §5).
//!
//! The session stores everything in full form. A viewer is `dm` or a creature handle; this
//! module decides what that viewer gets: the DM sees everything, a player sees its own
//! creature in full and everyone else as observed, never sees an event outside its visibility,
//! and gets every roll in the `player` view.

use std::collections::{BTreeMap, HashSet};

use nat20_api_contract::{
    Anchor, AnchorObserved, AnchorView, CardChoiceView, CardDm, CardPlayer, CheckView, Condition,
    CreatureFull, CreatureObserved, DeedDm, EncounterView, Event, EventKind, GroundItem,
    GroundItemObserved, Handle, Light, MarginNote, MarginNoteDm, MarkObserved, MarkView, Mode,
    NpcDm, NpcHeard, NpcKnown, OwnMovePlayer, PeopleView, PlaceKnown, PointFt, ReachView, RoadDm,
    RoadKnown, RoadUnexplored, RollView, Sheet, SpawnView, State, TripView, UnplacedIllusion,
    Visibility, WorldDm, WorldPlayer, WorldPosition,
};

use crate::render;

/// Who a response is for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Viewer {
    /// The DM: sees everything.
    Dm,
    /// A creature's player.
    Creature(String),
}

impl Viewer {
    /// `dm` or a creature handle.
    pub fn parse(raw: &str) -> Self {
        if raw == "dm" {
            Viewer::Dm
        } else {
            Viewer::Creature(raw.to_owned())
        }
    }
}

/// The scene state in full form, before projection.
pub struct FullState {
    pub mode: Mode,
    pub scene_id: Option<String>,
    pub round: Option<u32>,
    /// The light over the place; `None` for Bright Light (API-80).
    pub light: Option<Light>,
    pub initiative: Vec<Handle>,
    pub creatures: Vec<CreatureFull>,
    pub anchors: Vec<Anchor>,
    /// Items lying on the ground in the scene, in the order they came there (protocol §4.19).
    pub ground_items: Vec<GroundItem>,
    /// Told illusions with a place in the scene, in the order they were laid (protocol §4.24).
    pub marks: Vec<MarkView>,
    /// Lasting illusions with no mark yet: the DM's to place.
    pub unplaced_illusions: Vec<UnplacedIllusion>,
    /// Session flags, sorted.
    pub flags: Vec<String>,
    /// The scene's checks with whether each was rolled.
    pub checks: Vec<CheckView>,
    /// The scene's encounters with which one runs and whether its surrender is available.
    pub encounters: Vec<EncounterView>,
    /// The scene's spawns with whether each was placed.
    pub spawns: Vec<SpawnView>,
    /// The living creatures that surrendered or are tied up.
    pub captives: Vec<Handle>,
    /// The living world, once a campaign runs.
    pub world: Option<WorldFull>,
    /// The deeds a site session's memory holds, with no campaign (API-121). The DM's alone.
    pub site_deeds: Vec<DeedDm>,
    /// The party map's margin notes, every one with whether it shows (decision 0104).
    pub notes: Vec<MarginNoteDm>,
}

/// The world in full, and who may drive the caravan.
pub struct WorldFull {
    /// The DM's view.
    pub view: WorldDm,
    /// The handles that may call `travel`.
    pub drivers: Vec<String>,
    /// How long each road out of the caravan's place takes, by road id (API-49).
    pub reach: BTreeMap<String, ReachView>,
    /// The route to the escort's destination, cut before the first undiscovered place (API-49).
    pub trip: Option<TripView>,
}

/// The creature `c` as `me`, another creature of the scene, sees it.
fn observed(me: &CreatureFull, c: &CreatureFull) -> CreatureObserved {
    CreatureObserved {
        handle: c.handle.clone(),
        name: c.name.clone(),
        side: c.side,
        position_ft: c.position_ft,
        distance_ft: distance_ft(me.position_ft, c.position_ft),
        health: c.health,
        // Every SRD condition is visible until vision exists, except Invisible: an
        // invisible creature is unseen (protocol.md §5).
        conditions: c
            .conditions
            .iter()
            .copied()
            .filter(|c| *c != Condition::Invisible)
            .collect(),
        // Who laid a condition the viewer sees: the holder of a grapple is never hidden
        // from anyone at the table (protocol.md §5).
        condition_sources: c
            .condition_sources
            .iter()
            .filter(|s| s.condition != Condition::Invisible)
            .cloned()
            .collect(),
        // A fire and a knot are never hidden from anyone at the table (§5).
        in_plain_sight: c.in_plain_sight.clone(),
        // Everyone sees whose body is not their own, and whose doing that is (§5).
        effects: c
            .effects
            .iter()
            .filter(|e| e.compelled.is_some())
            .cloned()
            .collect(),
        form: c.form.clone(),
    }
}

/// The state as `viewer` may see it. `None` when a creature viewer is not in the scene.
pub fn state(viewer: &Viewer, full: FullState) -> Option<State> {
    let FullState {
        mode,
        scene_id,
        round,
        light,
        initiative,
        creatures,
        anchors,
        ground_items,
        marks,
        unplaced_illusions,
        flags,
        checks,
        encounters,
        spawns,
        captives,
        world,
        site_deeds,
        notes,
    } = full;
    let handle = match viewer {
        Viewer::Dm => {
            return Some(State::Dm {
                mode,
                scene_id,
                round,
                light,
                initiative,
                creatures,
                anchors: anchors
                    .into_iter()
                    .map(|a| AnchorView {
                        id: a.id,
                        name: a.name,
                        position_ft: a.position_ft,
                    })
                    .collect(),
                ground_items,
                marks,
                unplaced_illusions,
                flags,
                checks,
                encounters,
                spawns,
                captives,
                world: world.map(|w| w.view),
                site_deeds,
                notes,
            });
        }
        Viewer::Creature(handle) => handle,
    };
    let me = creatures.iter().find(|c| c.handle.0 == *handle)?.clone();
    let others: Vec<CreatureObserved> = creatures
        .iter()
        .filter(|c| c.handle.0 != *handle)
        .map(|c| observed(&me, c))
        .collect();
    Some(State::Player {
        viewer: Handle(handle.clone()),
        mode,
        scene_id,
        round,
        light,
        initiative,
        anchors: anchors
            .into_iter()
            .map(|a| AnchorObserved {
                distance_ft: distance_ft(me.position_ft, a.position_ft),
                id: a.id,
                name: a.name,
                position_ft: a.position_ft,
            })
            .collect(),
        // Items on the ground are seen by everyone there, as the anchors are (protocol §5).
        ground_items: ground_items
            .into_iter()
            .map(|g| GroundItemObserved {
                distance_ft: distance_ft(me.position_ft, g.position_ft),
                handle: g.handle,
                item: g.item,
                name: g.name,
                position_ft: g.position_ft,
            })
            .collect(),
        marks: marks_seen(&me, &others, marks),
        me,
        others,
        world: world.map(|w| world_for(handle, w)),
        notes: notes_shown(notes),
    })
}

/// The marks as `me` sees them: what each pretends to be and who, of the creatures `me` perceives,
/// notices it; never whose spell it is (protocol §5).
fn marks_seen(
    me: &CreatureFull,
    others: &[CreatureObserved],
    marks: Vec<MarkView>,
) -> Vec<MarkObserved> {
    let seen = |h: &Handle| *h == me.handle || others.iter().any(|c| c.handle == *h);
    marks
        .into_iter()
        .map(|m| MarkObserved {
            distance_ft: distance_ft(me.position_ft, m.position_ft),
            handle: m.handle,
            name: m.name,
            kind: m.kind,
            position_ft: m.position_ft,
            noticed: m.noticed.into_iter().filter(seen).collect(),
        })
        .collect()
}

/// The margin notes a party seat sees (decision 0104): those that show, each with its hand,
/// sheet, lines and whether it is struck; never its trigger, its deed or what checks it. The
/// same for every seat: the map is the company's.
fn notes_shown(notes: Vec<MarginNoteDm>) -> Vec<MarginNote> {
    notes
        .into_iter()
        .filter(|n| n.shows)
        .map(|n| MarginNote {
            id: n.id,
            hand: n.hand,
            sheet: n.sheet,
            drawing: n.drawing,
            lines: n.lines,
            struck: n.struck,
        })
        .collect()
}

/// The world as one player sees it (protocol §5): discovered places only; a road whose ends
/// are both discovered in full, a road with one discovered end without where it leads; no
/// deck zones, no route, no scene ids.
fn world_for(handle: &str, full: WorldFull) -> WorldPlayer {
    let WorldFull {
        view,
        drivers,
        reach,
        trip,
    } = full;
    let known: HashSet<&str> = view
        .places
        .iter()
        .filter(|p| p.discovered)
        .map(|p| p.id.as_str())
        .collect();
    let (roads, unexplored) = roads_for(&view.roads, &known, &reach);
    let at = position_for(view.at, &view.roads, &known);
    WorldPlayer {
        clock: view.clock,
        at,
        today: view.today,
        drives: drivers.iter().any(|d| d == handle),
        places: view
            .places
            .iter()
            .filter(|p| p.discovered)
            .map(|p| PlaceKnown {
                id: p.id.clone(),
                name: p.name.clone(),
                kind: p.kind.clone(),
                market: p.market,
                inn_cp: p.inn_cp,
            })
            .collect(),
        roads,
        unexplored,
        caravan: view.caravan,
        card: view.card.map(card_for),
        escort: view.escort.map(|e| e.contract),
        trip,
        scout: view.scout,
        npcs: npcs_known(handle, &view.npcs, &view.deeds),
        heard: npcs_heard(handle, &view.npcs),
        peoples: peoples_known(handle, &view.npcs, view.peoples),
    }
}

/// The roads whose ends the party both knows, and those it knows one end of.
fn roads_for(
    all: &[RoadDm],
    known: &HashSet<&str>,
    reach: &BTreeMap<String, ReachView>,
) -> (Vec<RoadKnown>, Vec<RoadUnexplored>) {
    let mut roads = Vec::new();
    let mut unexplored = Vec::new();
    for road in all {
        match (
            known.contains(road.from.as_str()),
            known.contains(road.to.as_str()),
        ) {
            (true, true) => roads.push(RoadKnown {
                id: road.id.clone(),
                from: road.from.clone(),
                to: road.to.clone(),
                miles: road.miles,
                terrain: road.terrain,
                good_road: road.good_road,
                max_pace: road.max_pace,
                reach: reach.get(&road.id).copied(),
            }),
            (true, false) | (false, true) => unexplored.push(RoadUnexplored {
                id: road.id.clone(),
                from: if known.contains(road.from.as_str()) {
                    road.from.clone()
                } else {
                    road.to.clone()
                },
                miles: road.miles,
                terrain: road.terrain,
                good_road: road.good_road,
                max_pace: road.max_pace,
                reach: reach.get(&road.id).copied(),
            }),
            (false, false) => {}
        }
    }
    (roads, unexplored)
}

/// Where the party is. A party that turned back towards where it set out came from the road's
/// undiscovered end: players see the position from the end they know instead, never the other's
/// name.
fn position_for(at: WorldPosition, roads: &[RoadDm], known: &HashSet<&str>) -> WorldPosition {
    match at {
        WorldPosition::OnRoad {
            road,
            came_from,
            miles_left,
        } if !known.contains(came_from.as_str()) => {
            let full_road = roads.iter().find(|r| r.id == road);
            let other = full_road.map(|r| if r.from == came_from { &r.to } else { &r.from });
            WorldPosition::OnRoad {
                came_from: other.cloned().unwrap_or_default(),
                miles_left: full_road.map_or(0, |r| r.miles.saturating_sub(miles_left)),
                road,
            }
        }
        at => at,
    }
}

/// A player reads the words only: the customs a choice touches are the DM's (API-55).
fn card_for(card: CardDm) -> CardPlayer {
    CardPlayer {
        target: card.target,
        text: card.text,
        choices: card
            .choices
            .into_iter()
            .map(|choice| CardChoiceView {
                id: choice.id,
                text: choice.text,
            })
            .collect(),
        said: card.said,
        waiting_for: card.waiting_for,
        // Who said it and what it tries: never its DC, nor what it brings (API-56).
        own_move: card.own_move.map(|mv| OwnMovePlayer {
            actor: mv.actor,
            ability: mv.ability,
            skill: mv.skill,
        }),
    }
}

fn has_seen(npc: &NpcDm, handle: &str) -> bool {
    npc.seen.iter().any(|s| s.by.0 == handle)
}

fn has_heard_of(npc: &NpcDm, handle: &str) -> bool {
    npc.heard_by.iter().any(|h| h.0 == handle)
}

/// The people this character has seen, and only what the party can see (API-48, API-59): never
/// Hit Points, attitude, notes, a deed id, `by`, day or contract.
fn npcs_known(handle: &str, npcs: &[NpcDm], deeds: &[DeedDm]) -> Vec<NpcKnown> {
    npcs.iter()
        .filter_map(|n| {
            let seen = n.seen.iter().find(|s| s.by.0 == handle)?;
            Some(NpcKnown {
                id: n.id.clone(),
                name: n.name.clone(),
                names: n.names.clone(),
                look: n.look.clone(),
                place: n.place.clone(),
                alive: n.alive,
                last_seen: seen.place.clone(),
                remembers: remembered(n, handle, deeds),
            })
        })
        .collect()
}

/// People this character has only heard of (rule N5): a name and a rumour.
fn npcs_heard(handle: &str, npcs: &[NpcDm]) -> Vec<NpcHeard> {
    npcs.iter()
        .filter(|n| has_heard_of(n, handle) && !has_seen(n, handle))
        .map(|n| NpcHeard {
            id: n.id.clone(),
            name: n.name.clone(),
            names: n.names.clone(),
            heard: n.heard.clone(),
        })
        .collect()
}

/// The peoples of the persons this character has seen or heard of (API-63): known through one of
/// their own, never before.
fn peoples_known(handle: &str, npcs: &[NpcDm], peoples: Vec<PeopleView>) -> Vec<PeopleView> {
    let met = |p: &PeopleView| {
        npcs.iter().any(|n| {
            n.people.as_deref() == Some(p.id.as_str())
                && (has_seen(n, handle) || has_heard_of(n, handle))
        })
    };
    peoples.into_iter().filter(met).collect()
}

/// What person `n` remembers of `handle`'s doings (rule N6): a line only for a deed the world
/// remembers and `n` saw; the "you" form when `handle` did it, else "your company"; newest
/// first by contract and day (deeds of one day keep the world file's order), at most three;
/// none for the dead.
fn remembered(n: &NpcDm, handle: &str, deeds: &[DeedDm]) -> Vec<String> {
    if !n.alive {
        return Vec::new();
    }
    let mut lines: Vec<(&DeedDm, &str)> = n
        .remembers
        .iter()
        .filter_map(|r| {
            let deed = deeds
                .iter()
                .find(|d| d.deed == r.deed && d.saw.contains(&n.id))?;
            let you = deed.by.iter().any(|b| b.0 == handle);
            Some((
                deed,
                if you {
                    r.you.as_str()
                } else {
                    r.company.as_str()
                },
            ))
        })
        .collect();
    lines.sort_by_key(|(a, _)| std::cmp::Reverse((a.contract, a.day)));
    lines
        .into_iter()
        .take(3)
        .map(|(_, line)| line.to_owned())
        .collect()
}

/// A sheet goes only to its owner and the DM (Rule 3): `None` for anyone else.
pub fn sheet(viewer: &Viewer, sheet: Sheet) -> Option<Sheet> {
    match viewer {
        Viewer::Dm => Some(sheet),
        Viewer::Creature(handle) if *handle == sheet.handle.0 => Some(sheet),
        Viewer::Creature(_) => None,
    }
}

/// Whether the loaded scene stands as the party left it, which is the DM's to know (the §5 table).
pub fn again(viewer: &Viewer, again: bool) -> bool {
    again && *viewer == Viewer::Dm
}

/// Whether `viewer` may list `actor`'s options, with their `unavailable` reasons and the turn's
/// `budget`: its owner and the DM only (Rule 3, the §5 table), as for a sheet.
pub fn lists_options(viewer: &Viewer, actor: &str) -> bool {
    match viewer {
        Viewer::Dm => true,
        Viewer::Creature(handle) => handle == actor,
    }
}

fn distance_ft(p: PointFt, q: PointFt) -> f32 {
    let d =
        ((p.x_ft - q.x_ft).powi(2) + (p.y_ft - q.y_ft).powi(2) + (p.z_ft - q.z_ft).powi(2)).sqrt();
    (d * 10.0).round() / 10.0
}

/// Whether `viewer` may see an event with `visibility`.
pub fn sees(viewer: &Viewer, visibility: &Visibility) -> bool {
    match (viewer, visibility) {
        (Viewer::Dm, _) | (_, Visibility::Public) => true,
        (Viewer::Creature(_), Visibility::Dm) => false,
        (Viewer::Creature(own), Visibility::Owner { handle, also }) => {
            *own == handle.0 || also.as_ref().is_some_and(|h| *own == h.0)
        }
    }
}

/// The event as `viewer` may see it, with its text rendered for that view; `None` when the
/// viewer may not see it at all.
pub fn event(viewer: &Viewer, full: &Event) -> Option<Event> {
    if !sees(viewer, &full.visibility) {
        return None;
    }
    let kind = match (&full.kind, viewer) {
        (EventKind::Roll { roll }, Viewer::Creature(_)) => EventKind::Roll {
            roll: player_roll(roll),
        },
        (other, _) => other.clone(),
    };
    Some(Event {
        seq: full.seq,
        round: full.round,
        scene: full.scene.clone(),
        visibility: full.visibility.clone(),
        text: render::text(&kind),
        kind,
    })
}

/// Dice, total and outcome: what is said at the table.
fn player_roll(full: &RollView) -> RollView {
    match full {
        RollView::Full {
            id,
            kind,
            label,
            roller,
            target,
            dice,
            total,
            outcome,
            advantage,
            ..
        } => RollView::Player {
            id: id.clone(),
            kind: *kind,
            label: label.clone(),
            roller: roller.clone(),
            target: target.clone(),
            dice: dice.clone(),
            total: *total,
            outcome: *outcome,
            advantage: *advantage,
        },
        player => player.clone(),
    }
}

#[cfg(test)]
mod turned_back_tests {
    use super::*;
    use nat20_api_contract::{NpcAttitude, NpcSeen, PeopleView};

    /// The DM's world from the travel fixture: on the tower trail, 8 miles from the
    /// undiscovered tower, having set out from the inn.
    fn dm_world() -> WorldDm {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../contract/fixtures/travel.jsonl"
        );
        let line = std::fs::read_to_string(path)
            .unwrap()
            .lines()
            .find(|l| l.contains(r#""id": "tr-15""#) || l.contains(r#""id":"tr-15""#))
            .unwrap()
            .to_owned();
        let v: serde_json::Value = serde_json::from_str(&line).unwrap();
        serde_json::from_value(v["response"]["result"]["state"]["world"].clone()).unwrap()
    }

    #[test]
    fn a_people_is_known_only_through_one_of_its_own() {
        let mut view = dm_world();
        view.peoples = vec![
            PeopleView {
                id: "corrins".into(),
                name: "the Corrins".into(),
                line: "Roadfolk.".into(),
            },
            PeopleView {
                id: "hillmen".into(),
                name: "the hillmen".into(),
                line: "Nobody has met one.".into(),
            },
        ];
        let person = |id: &str, seen_by: &[&str], heard_by: &[&str]| NpcDm {
            id: id.into(),
            name: id.into(),
            names: vec![],
            look: None,
            heard: None,
            people: Some("corrins".into()),
            remembers: vec![],
            place: None,
            anchor: None,
            monster: "commoner".into(),
            attitude: NpcAttitude::Friendly,
            alive: true,
            met: false,
            hp: None,
            notes: None,
            seen: seen_by
                .iter()
                .map(|h| NpcSeen {
                    by: Handle((*h).into()),
                    place: None,
                })
                .collect(),
            heard_by: heard_by.iter().map(|h| Handle((*h).into())).collect(),
        };
        view.npcs = vec![
            person("bel", &["bren"], &[]),
            person("tam", &[], &["maren"]),
        ];
        let peoples = |handle: &str| {
            world_for(
                handle,
                WorldFull {
                    view: view.clone(),
                    drivers: Vec::new(),
                    reach: Default::default(),
                    trip: None,
                },
            )
            .peoples
            .into_iter()
            .map(|p| p.id)
            .collect::<Vec<_>>()
        };
        assert_eq!(peoples("bren"), ["corrins"], "seen");
        assert_eq!(peoples("maren"), ["corrins"], "heard of");
        assert!(peoples("ilsa").is_empty(), "neither: never before");
    }

    #[test]
    fn a_turned_back_party_never_shows_the_undiscovered_end() {
        let mut view = dm_world();
        // Turned back towards the inn: the DM's position names the tower as where it came from.
        view.at = nat20_api_contract::WorldPosition::OnRoad {
            road: "tower_trail".into(),
            came_from: "old_tower".into(),
            miles_left: 15,
        };
        let player = world_for(
            "maren",
            WorldFull {
                view,
                drivers: Vec::new(),
                reach: Default::default(),
                trip: None,
            },
        );
        assert_eq!(
            player.at,
            nat20_api_contract::WorldPosition::OnRoad {
                road: "tower_trail".into(),
                came_from: "crossing_inn".into(),
                miles_left: 5,
            }
        );
    }
}

#[cfg(test)]
mod remembered_tests {
    use super::*;
    use nat20_api_contract::{NpcAttitude, NpcRemembers};

    fn line(deed: &str) -> NpcRemembers {
        NpcRemembers {
            deed: deed.into(),
            you: format!("you {deed}"),
            company: format!("company {deed}"),
        }
    }

    fn deed(id: &str, by: &str, contract: u32, day: u32, saw: &[&str]) -> DeedDm {
        DeedDm {
            deed: id.into(),
            by: vec![Handle(by.into())],
            day,
            contract,
            saw: saw.iter().map(|s| s.to_string()).collect(),
        }
    }

    #[test]
    fn a_person_remembers_only_what_they_saw_newest_first_three_at_most_and_nothing_once_dead() {
        let mut gwyn = NpcDm {
            id: "gwyn".into(),
            name: "Gwyn".into(),
            names: vec![],
            look: None,
            heard: None,
            people: None,
            remembers: ["fed", "shooed", "paid", "sang", "unseen"]
                .map(line)
                .to_vec(),
            place: None,
            anchor: None,
            monster: "commoner".into(),
            attitude: NpcAttitude::Friendly,
            alive: true,
            met: true,
            hp: None,
            notes: None,
            seen: vec![],
            heard_by: vec![],
        };
        let deeds = [
            deed("fed", "bren", 1, 2, &["gwyn"]),
            deed("shooed", "maren", 1, 5, &["gwyn"]),
            deed("paid", "bren", 2, 1, &["gwyn", "tam"]),
            deed("sang", "bren", 1, 1, &["gwyn"]),
            // Done, but Gwyn wasn't there: she can't remember it.
            deed("unseen", "bren", 3, 1, &["tam"]),
        ];
        // Newest first by contract, then day; "you" for what bren did, "company" for maren's.
        assert_eq!(
            remembered(&gwyn, "bren", &deeds),
            ["you paid", "company shooed", "you fed"]
        );
        assert_eq!(
            remembered(&gwyn, "maren", &deeds),
            ["company paid", "you shooed", "company fed"]
        );
        gwyn.alive = false;
        assert!(remembered(&gwyn, "bren", &deeds).is_empty());
    }
}
