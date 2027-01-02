//! Whom of the pack's own people the human has met (AGT-217). A pack with no world clock has no
//! `npcs` in the engine's view, so the table keeps this itself, from what reached the human and
//! nothing else (Rule 3): the narration shown to them, the creatures in their own view, and the
//! public events of a surrender and a death.

use indexmap::IndexMap;
use nat20_api_contract::{CreatureObserved, EventKind, Handle, HealthBand, LifeState, State};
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
    /// The creature they were in that scene or before it.
    body: Option<Body>,
    dead: bool,
}

/// A creature of a scene. Handles come back: another scene may give one to somebody else.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Body {
    scene: String,
    handle: String,
}

/// The pack's people the human has met or heard of, by id, and the scene being played.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PeopleMet {
    scene: String,
    /// Who died in this scene.
    dead: Vec<String>,
    people: IndexMap<String, Met>,
    /// Whom the Narrator made up (rule B4 of `docs/design/trust-the-narrator-design.md`), in the
    /// order they came.
    #[serde(default)]
    pub made_up: Vec<MadeUp>,
}

/// Somebody the Narrator made up, for the rest of the story.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MadeUp {
    /// Their id: the creature's handle, unless they were named after they stood there.
    pub id: String,
    /// Every form of their name, the one the table calls them by first.
    pub names: Vec<String>,
    /// Who they are in a word or two («возница»), if the Narrator said.
    pub look: Option<String>,
    /// What they fight as: an entry of the pack's list or of the bestiary. None for one named
    /// after they stood there.
    pub entry: Option<String>,
}

impl PackPerson {
    fn stands_in(&self, scene: &str) -> Option<&Stand> {
        self.stands.iter().find(|s| s.scene == scene)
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
    /// The creature `who` is in this scene: the one the scene gives them, else the one they were
    /// already, when this scene has no creature of its own by that handle and so the party brought
    /// it, else the one of their own id. None while the play has not said which of several.
    fn handle<'a>(&'a self, book: &PeopleBook, who: &'a PackPerson) -> Option<&'a str> {
        let stand = who.stands_in(&self.scene);
        if let Some([one]) = stand.map(|s| s.handles.as_slice()) {
            return Some(one);
        }
        let own = |handle: &String| {
            let own = book.own.get(&self.scene);
            own.is_some_and(|own| own.contains(handle))
        };
        let body = self.people.get(&who.id).and_then(|m| m.body.as_ref());
        body.filter(|b| b.scene == self.scene || !own(&b.handle))
            .map(|b| b.handle.as_str())
            .or_else(|| {
                stand
                    .is_none_or(|s| s.handles.is_empty())
                    .then_some(&who.id)
            })
    }

    fn met(&mut self, id: &str) -> &mut Met {
        self.people.entry(id.to_owned()).or_default()
    }

    /// A narration the human was shown: whoever it names is heard of. One who is no creature of
    /// this scene and whom the pack has present in it is met by it too, since the engine shows
    /// nobody such a person; a creature is met only when the human's own view has it ([`Self::sees`]).
    pub fn told(&mut self, book: &PeopleBook, text: &str) {
        for who in book.npcs.iter().filter(|n| n.is_named(text)) {
            let stand = who.stands_in(&self.scene);
            let present = stand.is_some_and(|s| s.handles.is_empty());
            let here = present.then(|| self.scene.clone());
            let met = self.met(&who.id);
            met.named = true;
            met.seen = here.or(met.seen.take());
        }
    }

    /// What a public event says of them: the scene that opens, which goblin gave up, who died.
    pub fn happened(&mut self, book: &PeopleBook, kind: &EventKind) {
        match kind {
            EventKind::SceneLoaded { scene_id, .. } => self.opens(scene_id),
            EventKind::Surrendered { handles } => self.gave_up(book, handles),
            EventKind::LifeState {
                target,
                state: LifeState::Dead,
            } => {
                self.dead.push(target.0.clone());
                let is = |n: &&PackPerson| self.handle(book, n) == Some(&target.0);
                let dead: Vec<String> = book.npcs.iter().filter(is).map(|n| n.id.clone()).collect();
                for id in dead {
                    self.met(&id).dead = true;
                }
            }
            _ => {}
        }
    }

    fn opens(&mut self, scene: &str) {
        scene.clone_into(&mut self.scene);
        self.dead.clear();
    }

    /// Whether the table saw them die.
    pub fn is_dead(&self, id: &str) -> bool {
        self.people.get(id).is_some_and(|m| m.dead)
    }

    /// `id` is the creature `handle` of the scene being played.
    pub fn is_body(&mut self, id: &str, handle: &str) {
        let scene = self.scene.clone();
        self.met(id).body = Some(Body {
            scene,
            handle: handle.to_owned(),
        });
    }

    /// The living creature of the scene being played `id` is, as far as the table knows.
    pub fn body_here(&self, id: &str) -> Option<&str> {
        let body = self.people.get(id)?.body.as_ref()?;
        let lives = body.scene == self.scene && !self.dead.contains(&body.handle);
        lives.then_some(body.handle.as_str())
    }

    /// Who the creature `handle` of the scene being played is, when it is somebody.
    pub fn who_is(&self, handle: &str) -> Option<&str> {
        let ids = self.people.keys().map(String::as_str);
        ids.into_iter()
            .find(|id| self.body_here(id) == Some(handle))
    }

    /// The pack's people the scene being played has creatures for, each with those creatures.
    pub fn own_here(&self, book: &PeopleBook) -> Vec<(String, Vec<String>)> {
        let here = book.npcs.iter().filter_map(|who| {
            let stand = who.stands_in(&self.scene)?;
            (!stand.handles.is_empty()).then(|| (who.id.clone(), stand.handles.clone()))
        });
        here.collect()
    }

    /// Which creature of the scene being played `id` turned out to be, for whom the scene has
    /// several: the first who gives up, or whom the Narrator says. They are that one from then on;
    /// one who died before anybody heard the name was not them. `Err` says who they are already.
    pub fn turns_out(&mut self, id: &str, handle: &str) -> Result<(), String> {
        if let Some(is) = self.body_here(id).filter(|is| *is != handle) {
            return Err(format!("{id} is {is} already: a person is one creature."));
        }
        if self.people.get(id).is_some_and(|m| m.dead && m.named) {
            return Err(format!("{id} is dead."));
        }
        self.is_body(id, handle);
        self.met(id).dead = self.dead.iter().any(|d| d == handle);
        Ok(())
    }

    fn gave_up(&mut self, book: &PeopleBook, handles: &[Handle]) {
        for who in &book.npcs {
            let Some(stand) = who.stands_in(&self.scene) else {
                continue;
            };
            let one = handles.iter().find(|h| stand.handles.contains(&h.0));
            if let Some(one) = one.filter(|_| stand.handles.len() > 1) {
                // The second who gives up is nobody new.
                let _ = self.turns_out(&who.id, &one.0);
            }
        }
    }

    /// The human's own view of the scene.
    pub fn sees(&mut self, book: &PeopleBook, state: &State) {
        let State::Player {
            scene_id, others, ..
        } = state
        else {
            return;
        };
        // A story that goes on from a save reads no opening of the scene it stands in.
        if let Some(scene) = scene_id.as_deref().filter(|s| *s != self.scene) {
            self.opens(scene);
        }
        self.sees_creatures(book, others);
    }

    /// The creatures the human sees now.
    pub(crate) fn sees_creatures(&mut self, book: &PeopleBook, others: &[CreatureObserved]) {
        for who in &book.npcs {
            let known = self
                .handle(book, who)
                .or_else(|| self.only_one_left(who, others));
            let seen = known.filter(|h| others.iter().any(|c| c.handle.0 == *h));
            if let Some(handle) = seen.map(str::to_owned) {
                self.is_body(&who.id, &handle);
                self.met(&who.id).seen = Some(self.scene.clone());
            }
        }
    }

    /// The one creature in sight who can still be a named person the scene has several for: a
    /// goblin knocked out and spared gives no `surrendered`.
    fn only_one_left<'a>(
        &self,
        who: &'a PackPerson,
        others: &[CreatureObserved],
    ) -> Option<&'a str> {
        self.people.get(&who.id).filter(|m| m.named && !m.dead)?;
        let stand = who.stands_in(&self.scene)?;
        let alive =
            |h: &&String| !self.dead.contains(h) && others.iter().any(|c| c.handle.0 == **h);
        let mut left = stand.handles.iter().filter(alive);
        left.next()
            .filter(|_| left.next().is_none())
            .map(String::as_str)
    }

    /// Those of [`Self::listed`] the Narrator made up: a pack with a world keeps the others itself.
    pub fn listed_made_up(&self, names: &SeatNames, others: &[CreatureObserved]) -> Vec<Person> {
        let made_up = names.people.npcs.iter().filter(|who| who.made_up);
        made_up
            .filter_map(|who| self.listed_one(who, names, others))
            .collect()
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
        // The page has nothing to say of somebody made up before the human hears who they are.
        if who.made_up && !met.named {
            return None;
        }
        let handle = self.handle(&names.people, who);
        let seen = others.iter().find(|c| Some(c.handle.0.as_str()) == handle);
        let health = seen.map(|c| c.health);
        let state = self.state(who, met, health)?;
        // Until the name is told they are the creature the human saw, never the pack's own id.
        let creature = seen.map(|c| c.handle.0.as_str());
        let id = if met.named {
            &who.id
        } else {
            creature.or(met.body.as_ref().map(|b| b.handle.as_str()))?
        };
        let here = matches!(state, PersonState::Here | PersonState::Unconscious);
        let last_seen = met
            .seen
            .as_ref()
            .filter(|_| state == PersonState::Elsewhere);
        Some(Person {
            id: id.to_owned(),
            name: names.person(id),
            forms: if met.named {
                who.names.clone()
            } else {
                Vec::new()
            },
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
            let stand = who.stands_in(&self.scene);
            met.seen.as_deref() == Some(&self.scene) && stand.is_some_and(|s| s.handles.is_empty())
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
