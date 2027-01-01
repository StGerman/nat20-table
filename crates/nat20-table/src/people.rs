//! Whom of the pack's own people the human has met (AGT-217). A pack with no world clock has no
//! `npcs` in the engine's view, so the table keeps this itself, from what reached the human and
//! nothing else (Rule 3): the narration shown to them, the creatures in their own view, and the
//! public events of a surrender and a death.

use indexmap::IndexMap;
use nat20_api_contract::{CreatureObserved, EventKind, Handle, HealthBand, LifeState};
use nat20_seat_contract::{Person, PersonState};
use serde::{Deserialize, Serialize};

use crate::mentions::whole_word;
use crate::seat_lines::{PackPerson, PeopleBook, SeatNames};

/// A scene of the pack a person is in, and the creatures there who may be them: none for one who
/// is no creature, several when the play says which (whichever goblin gives up).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stand {
    /// The scene's id.
    pub scene: String,
    /// The creatures' handles.
    pub handles: Vec<String>,
}

/// What the human knows of one of the pack's people.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
struct Met {
    /// Their name was told.
    named: bool,
    /// The scene the human last saw them in.
    seen: Option<String>,
    /// The creature they are, once the play has said it.
    handle: Option<String>,
    dead: bool,
}

/// The pack's people the human has met or heard of, by id, and the scene being played.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PeopleMet {
    scene: Option<String>,
    people: IndexMap<String, Met>,
}

impl PackPerson {
    fn stands_in(&self, scene: Option<&str>) -> Option<&Stand> {
        self.stands.iter().find(|s| Some(s.scene.as_str()) == scene)
    }

    /// A name, not what anybody is («Осрик», not «староста»).
    fn is_named(&self, text: &str) -> bool {
        self.names
            .iter()
            .filter(|n| n.starts_with(char::is_uppercase))
            .any(|n| whole_word(n, text))
    }
}

impl PeopleMet {
    /// The creature `who` is now: the one the play settled on, else the scene's only one, else
    /// the one of their own id.
    fn handle<'a>(&'a self, who: &'a PackPerson) -> &'a str {
        let settled = self.people.get(&who.id).and_then(|m| m.handle.as_deref());
        let only = || match who.stands_in(self.scene.as_deref())?.handles.as_slice() {
            [one] => Some(one.as_str()),
            _ => None,
        };
        settled.or_else(only).unwrap_or(&who.id)
    }

    fn met(&mut self, id: &str) -> &mut Met {
        self.people.entry(id.to_owned()).or_default()
    }

    /// A narration the human was shown: whoever it names is heard of, and is met when the scene
    /// has them.
    pub fn told(&mut self, book: &PeopleBook, text: &str) {
        for who in book.npcs.iter().filter(|n| n.is_named(text)) {
            let here = who
                .stands_in(self.scene.as_deref())
                .map(|s| s.scene.clone());
            let met = self.met(&who.id);
            met.named = true;
            met.seen = here.or(met.seen.take());
        }
    }

    /// What a public event says of them: the scene that opens, which goblin gave up, who died.
    pub fn happened(&mut self, book: &PeopleBook, kind: &EventKind) {
        match kind {
            EventKind::SceneLoaded { scene_id, .. } => self.scene = Some(scene_id.clone()),
            EventKind::Surrendered { handles } => self.gave_up(book, handles),
            EventKind::LifeState {
                target,
                state: LifeState::Dead,
            } => {
                let dead = book.npcs.iter().filter(|n| self.handle(n) == target.0);
                for id in dead.map(|n| n.id.clone()).collect::<Vec<_>>() {
                    self.met(&id).dead = true;
                }
            }
            _ => {}
        }
    }

    fn gave_up(&mut self, book: &PeopleBook, handles: &[Handle]) {
        let scene = self.scene.clone();
        for who in &book.npcs {
            let Some(stand) = who.stands_in(scene.as_deref()) else {
                continue;
            };
            let one = handles.iter().find(|h| stand.handles.contains(&h.0));
            if let Some(one) = one.filter(|_| stand.handles.len() > 1) {
                self.met(&who.id).handle = Some(one.0.clone());
            }
        }
    }

    /// The creatures the human sees now.
    pub fn sees(&mut self, book: &PeopleBook, others: &[CreatureObserved]) {
        for who in &book.npcs {
            let handle = self.handle(who).to_owned();
            if others.iter().any(|c| c.handle.0 == handle) {
                let scene = self.scene.clone();
                let met = self.met(&who.id);
                met.seen = scene.or(met.seen.take());
                met.handle = Some(handle);
            }
        }
    }

    /// The pack's people for the People page, in the pack's order. One whose name nobody has told
    /// is listed as the creature they look like, and carries neither name nor id.
    pub fn listed(&self, names: &SeatNames, others: &[CreatureObserved]) -> Vec<Person> {
        let people = names.people.npcs.iter();
        people
            .filter_map(|who| self.listed_one(who, names, others))
            .collect()
    }

    fn listed_one(
        &self,
        who: &PackPerson,
        names: &SeatNames,
        others: &[CreatureObserved],
    ) -> Option<Person> {
        let nothing = Met::default();
        let met = self.people.get(&who.id).unwrap_or(&nothing);
        let handle = self.handle(who);
        let health = others
            .iter()
            .find(|c| c.handle.0 == handle)
            .map(|c| c.health);
        let named = met.named || handle == who.id;
        let state = self.state(who, met, health)?;
        let here = matches!(state, PersonState::Here | PersonState::Unconscious);
        let last_seen = met
            .seen
            .as_ref()
            .filter(|_| state == PersonState::Elsewhere);
        Some(Person {
            id: if named { &who.id } else { handle }.to_owned(),
            name: names.person(if named { &who.id } else { handle }),
            forms: if named { who.names.clone() } else { Vec::new() },
            state,
            look: who.look.clone().filter(|_| state != PersonState::Heard),
            heard: None,
            remembers: Vec::new(),
            health: health.filter(|_| here),
            last_seen: last_seen.and_then(|s| names.people.places.get(s).cloned()),
            in_scene: here.then_some(true),
        })
    }

    /// Where they stand for the human; none for one the human knows nothing of.
    fn state(
        &self,
        who: &PackPerson,
        met: &Met,
        health: Option<HealthBand>,
    ) -> Option<PersonState> {
        let bodiless = || {
            let stand = who.stands_in(self.scene.as_deref());
            met.handle.is_none()
                && met.seen == self.scene
                && stand.is_some_and(|s| s.handles.len() != 1)
        };
        match health {
            _ if met.dead => Some(PersonState::Dead),
            Some(HealthBand::Down) => Some(PersonState::Unconscious),
            Some(_) => Some(PersonState::Here),
            None if met.seen.is_none() => met.named.then_some(PersonState::Heard),
            None if bodiless() => Some(PersonState::Here),
            None => Some(PersonState::Elsewhere),
        }
    }
}
