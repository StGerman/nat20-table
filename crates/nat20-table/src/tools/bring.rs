//! Whom the Narrator brings in (rules B1 to B4 of `docs/design/trust-the-narrator-design.md`,
//! decision 0182, AGT-223): a creature of the pack's own list, any other of the bestiary the party
//! could face, and somebody made up, who has a name and a body from then on.

use super::*;
use crate::people::MadeUp;

/// What a call of `place_creature` asks for.
#[derive(Debug, Clone, Copy, Default)]
pub struct Bringing<'a> {
    /// An entry of the pack's list, or a stat block of the bestiary.
    pub entry: &'a str,
    /// The creature's handle. A person stands under their own id instead.
    pub handle: &'a str,
    /// The place it stands at.
    pub place: Option<&'a str>,
    /// The creature it stands beside, when no place is given.
    pub near: Option<&'a str>,
    /// What the table calls it; for somebody made up, who they are in a word or two.
    pub name: Option<&'a str>,
    /// The person it is, by id.
    pub person: Option<&'a str>,
    /// Every form of the name of somebody made up now; the first is what the table calls them.
    pub new_person: &'a [String],
    /// Its side, `hostile` or `neutral`, when the pack's list doesn't say.
    pub side: Option<&'a str>,
}

/// What a creature is placed from.
struct Block {
    /// The pack's entry, or one made of the bestiary's.
    entry: Value,
    /// The engine refuses it when the party couldn't face it (rule B2).
    capped: bool,
}

/// A snake_case id from a name: «Jory Pell» is `jory_pell`, «Марта» is `marta`.
fn id_of(name: &str) -> String {
    const CYRILLIC: [(char, &str); 33] = [
        ('а', "a"),
        ('б', "b"),
        ('в', "v"),
        ('г', "g"),
        ('д', "d"),
        ('е', "e"),
        ('ё', "e"),
        ('ж', "zh"),
        ('з', "z"),
        ('и', "i"),
        ('й', "y"),
        ('к', "k"),
        ('л', "l"),
        ('м', "m"),
        ('н', "n"),
        ('о', "o"),
        ('п', "p"),
        ('р', "r"),
        ('с', "s"),
        ('т', "t"),
        ('у', "u"),
        ('ф', "f"),
        ('х', "h"),
        ('ц', "ts"),
        ('ч', "ch"),
        ('ш', "sh"),
        ('щ', "sch"),
        ('ъ', ""),
        ('ы', "y"),
        ('ь', ""),
        ('э', "e"),
        ('ю', "yu"),
        ('я', "ya"),
    ];
    let mut id = String::new();
    for c in name.to_lowercase().chars() {
        let known = CYRILLIC.iter().find(|(from, _)| *from == c);
        match known {
            Some((_, to)) => id.push_str(to),
            None if c.is_ascii_alphanumeric() => id.push(c),
            None if !id.is_empty() && !id.ends_with('_') => id.push('_'),
            None => {}
        }
    }
    let id = id.trim_matches('_');
    if id.starts_with(|c: char| c.is_ascii_lowercase()) {
        id.into()
    } else {
        format!("somebody_{id}").trim_matches('_').into()
    }
}

impl DmTools {
    /// Brings in one creature (AGT-24, AGT-223): the DM names an entry, a new handle and where it
    /// stands (a place, or beside a creature), and for somebody made up every form of their name.
    pub async fn place_creature(&self, asked: Bringing<'_>) -> Outcome {
        if asked.new_person.is_empty() {
            return self.bring(asked).await;
        }
        let (id, names) = match self.newcomer(asked.new_person).await? {
            Ok(new) => new,
            Err(refused) => return Ok(refused),
        };
        let look = asked.name.map(str::trim).filter(|l| !l.is_empty());
        if let Some(why) = look.and_then(|l| self.game.with(|s| s.narration_refused(l))) {
            return Ok(ToolOutcome::refused(
                true,
                &format!(
                    "Not placed: the name {why}. With new_person it says who they are, nothing more."
                ),
            ));
        }
        let called = names.first().cloned();
        let placed = self
            .bring(Bringing {
                person: Some(&id),
                name: called.as_deref(),
                ..asked
            })
            .await?;
        if !placed.ok {
            return Ok(placed);
        }
        self.keeps_somebody(MadeUp {
            id: id.clone(),
            names,
            look: look.map(str::to_string),
            entry: Some(asked.entry.into()),
        });
        Ok(ToolOutcome::ok(&format!(
            "{}. They are a person of this story from now on: bring them into another scene with person {id}",
            placed.text
        )))
    }

    async fn bring(&self, asked: Bringing<'_>) -> Outcome {
        let person = asked.person.filter(|p| !p.is_empty());
        // A person stands under their own id, whatever handle the DM gave.
        let handle = person.unwrap_or(asked.handle).to_string();
        let text = person.and_then(|p| self.text_of(p));
        let made_up = person.and_then(|p| self.somebody(p));
        if let Some(person) = person
            && let Some(refused) = self.cannot_come(person, text.is_some(), &asked)
        {
            return Ok(refused);
        }
        // One who stands there already is not placed twice.
        if let Some(person) = person
            && self.scene_handles().await?.iter().any(|h| h == person)
        {
            return Ok(ToolOutcome::ok(&format!(
                "{person} stands in the scene already, under that handle: nothing to place."
            )));
        }
        // A person has their own stat block and coin, whatever entry the DM named: in the first
        // live Yellow Flag every person stood as a weretiger with an empty purse (MAP-71).
        let own = person.and_then(|p| text.as_ref()?.blocks.get(p).cloned());
        let own = own.or_else(|| made_up.as_ref()?.entry.clone());
        let entry = own.as_deref().unwrap_or(asked.entry);
        let side = asked.side.or(person.map(|_| "neutral"));
        let Some(block) = self.block(entry, side) else {
            return Ok(self.no_entry(entry));
        };
        let at = match self.stands_at(asked.place, asked.near).await? {
            Ok(at) => at,
            Err(refused) => return Ok(refused),
        };
        let returns = made_up.is_some();
        let given = asked.name.map(str::trim).filter(|g| !g.is_empty());
        // A person is called by their own name unless the DM gives another.
        let called = given
            .map(str::to_string)
            .or_else(|| made_up.and_then(|m| m.names.into_iter().next()))
            .or_else(|| {
                let text = text.as_ref()?;
                text.names.get(person?).cloned().filter(|n| !n.is_empty())
            })
            .or_else(|| {
                let name = block.entry["name"].as_str()?;
                Some(name.to_string()).filter(|n| !n.is_empty())
            });
        let cmd = self.place_command(&handle, &block, value(&at), called.as_deref(), person);
        let in_combat = self.game.with(|s| s.in_combat());
        let moved = match person {
            Some(person) if !asked.handle.is_empty() && asked.handle != person => format!(
                ". A person stands under their own id: the handle is {person}, not {}",
                asked.handle
            ),
            _ => String::new(),
        };
        let ok = if in_combat {
            format!("{handle} is here and joins the fight; initiative rolled{moved}")
        } else {
            format!("{handle} is here{moved}")
        };
        let guard = name_guard(self.game.clone(), "place_creature", given);
        // Placing a person is how the DM learns the world remembers them dead, or that the party left
        // them elsewhere: neither answer is a slip.
        let dead = person.map(|_| &["person_dead", "person_kept"][..]);
        let placed = send(&self.game, "dm", cmd, |_| ok, Some(guard), dead).await?;
        if !placed.ok {
            return Ok(match person {
                Some(person) => self.dead_or_refused(person, placed),
                None => placed,
            });
        }
        // The seat calls the creature by the DM's name, never by its handle.
        let called = given.or(called.as_deref().filter(|_| person.is_some()));
        self.game.with(|s| {
            match called {
                Some(called) => s.names.learn(&handle, called),
                None => {
                    let kind = block.entry["monster"].as_str().unwrap_or("");
                    s.names.learn_kind(&handle, kind);
                }
            }
            if returns {
                s.met.is_body(&handle, &handle);
            }
        });
        Ok(placed)
    }

    /// The engine's `place_creature` for `block` under `handle`. The one who left the company
    /// stands only as neutral, whatever their entry says (rule O3).
    fn place_command(
        &self,
        handle: &str,
        block: &Block,
        at: Value,
        called: Option<&str>,
        person: Option<&str>,
    ) -> Value {
        let side = if self.the_one_who_left() == Some(handle) {
            json!("neutral")
        } else {
            block.entry["side"].clone()
        };
        let mut cmd = json!({
            "cmd": "place_creature",
            "handle": handle,
            "monster": block.entry["monster"],
            "side": side,
            "at": at,
        });
        if block.capped {
            cmd["capped"] = json!(true);
        }
        if let Some(called) = called {
            cmd["name"] = json!(called);
        }
        for part in ["carries", "hurt"] {
            if !block.entry[part].is_null() {
                cmd[part] = block.entry[part].clone();
            }
        }
        if let Some(person) = person {
            cmd["npc"] = json!(person);
        }
        cmd
    }

    /// The stat block `entry` names: the pack's own, with what it carries, else the bestiary's,
    /// with no coin and on `side`, which is hostile unless the DM says otherwise.
    fn block(&self, entry: &str, side: Option<&str>) -> Option<Block> {
        if let Some(own) = self.stat_blocks().iter().find(|s| s.id == entry) {
            return Some(Block {
                entry: value(own),
                capped: false,
            });
        }
        let known = self.bestiary().iter().any(|b| b.monster == entry);
        known.then(|| Block {
            entry: json!({"monster": entry, "side": side.unwrap_or("hostile")}),
            capped: true,
        })
    }

    fn bestiary(&self) -> &[BestiaryEntry] {
        self.passes
            .as_ref()
            .map_or(&[][..], |p| p.bestiary.as_slice())
    }

    fn no_entry(&self, entry: &str) -> ToolOutcome {
        let ids: Vec<&str> = self.stat_blocks().iter().map(|s| s.id.as_str()).collect();
        let own = if ids.is_empty() {
            "the adventure has no list of its own".into()
        } else {
            format!("the adventure's own are {}", ids.join(", "))
        };
        plain_refusal(&format!(
            "no creature {entry}: {own}, and any other comes by its id in the bestiary"
        ))
    }

    /// The somebody the Narrator made up under this id.
    fn somebody(&self, id: &str) -> Option<MadeUp> {
        self.game
            .with(|s| s.met.made_up.iter().find(|m| m.id == id).cloned())
    }

    /// The refusal of a person nobody knows, of one a creature here already came to be, and of one
    /// made up who is dead. Somebody of another scene may walk in here (rule R4), and the engine
    /// refuses whoever the party left dead, tied or down elsewhere.
    fn cannot_come(&self, person: &str, listed: bool, asked: &Bringing<'_>) -> Option<ToolOutcome> {
        let (known, dead) = self.game.with(|s| {
            let known = s.names.people.npcs.iter().any(|n| n.id == person);
            (known, s.met.is_dead(person))
        });
        if dead && self.somebody(person).is_some() {
            return Some(ToolOutcome::refused(
                false,
                &format!("{person} is dead in this world and is not placed."),
            ));
        }
        if listed || known || !asked.new_person.is_empty() {
            return self.is_another(person, person);
        }
        let why = format!("dm: place_creature person refused: {person}");
        self.game.with(|s| s.retry("dm", &why));
        Some(ToolOutcome::refused(
            true,
            &format!(
                "Not placed: the story has no person {person}. Somebody you make up comes with new_person, every form of their name; a creature that is nobody in particular, without either."
            ),
        ))
    }

    /// The id and the name's forms of somebody the Narrator makes up, or why there is nobody new.
    async fn newcomer(
        &self,
        forms: &[String],
    ) -> Result<Result<(String, Vec<String>), ToolOutcome>, String> {
        let mut names: Vec<String> = Vec::new();
        for form in forms.iter().map(|f| f.trim()).filter(|f| !f.is_empty()) {
            if !names.iter().any(|n| n == form) {
                names.push(form.into());
            }
        }
        let refused = |why: String| {
            self.game
                .with(|s| s.retry("dm", &format!("dm: new_person refused: {why}")));
            Ok(Err(ToolOutcome::refused(
                true,
                &format!("Nobody new: {why}"),
            )))
        };
        let Some(first) = names.first().cloned() else {
            return refused("new_person holds every form of their name.".into());
        };
        if !names.iter().all(|n| n.starts_with(char::is_uppercase)) {
            return refused(
                "new_person holds a name and its forms, each with a capital letter; what somebody is goes into name."
                    .into(),
            );
        }
        if let Some(why) = self.game.with(|s| s.narration_refused(&names.join(", "))) {
            return refused(format!("the name {why}."));
        }
        if let Some(id) = self.bears(&names) {
            return refused(format!(
                "{first} is somebody of this story already: say person {id}, or give another name."
            ));
        }
        let here = self.scene_handles().await?;
        let base = id_of(&first);
        let taken = |id: &str| {
            here.iter().any(|h| h == id)
                || self.game.with(|s| {
                    let people = &s.names.people;
                    people.npcs.iter().any(|n| n.id == id)
                        || people.party.iter().any(|p| p.handle == id)
                        || people.own.values().flatten().any(|h| h == id)
                        || s.roster.iter().any(|r| r.id == id)
                })
        };
        let numbered = (2..).map(|n| format!("{base}_{n}"));
        let id = std::iter::once(base.clone())
            .chain(numbered)
            .find(|id| !taken(id));
        Ok(Ok((id.unwrap_or(base), names)))
    }

    /// Whoever of the story or the world bears one of `names` already, by id.
    fn bears(&self, names: &[String]) -> Option<String> {
        let any = |theirs: &[String]| theirs.iter().any(|n| names.contains(n));
        self.game.with(|s| {
            let people = &s.names.people;
            let npcs = people.npcs.iter().map(|n| (&n.id, &n.names));
            let party = people.party.iter().map(|p| (&p.handle, &p.names));
            let world = s.roster.iter().map(|r| (&r.id, &r.names));
            npcs.chain(party)
                .chain(world)
                .find(|(_, theirs)| any(theirs))
                .map(|(id, _)| id.clone())
        })
    }

    /// The table knows `who` from now on, and the Narrator's memory gets a line of them.
    fn keeps_somebody(&self, who: MadeUp) {
        let named = who.names.first().cloned().unwrap_or_default();
        let id = who.id.clone();
        self.game.with(|s| {
            let line = format!("{id} is somebody the Narrator made up: {named}");
            s.log(RecordKind::System, &line, "table", About::default());
            s.met.made_up.push(who);
            s.know_made_up();
        });
        self.with(|d| {
            d.made_up = Some(format!(
                "{named} is a person you made up; place_creature brings them in with person {id}"
            ));
        });
    }

    /// Whom the Narrator just made up, said once.
    pub(crate) fn just_made_up(&self) -> Option<String> {
        self.with(|d| d.made_up.take())
    }

    fn own_people_here(&self) -> Vec<(String, Vec<String>)> {
        self.game.with(|s| s.met.own_here(&s.names.people))
    }

    /// Whether the scene's file has `handle` for the pack's `person`.
    pub(super) fn may_be(&self, handle: &str, person: &str) -> bool {
        let here = self.own_people_here();
        let mut of = here.iter().filter(|(id, _)| id == person);
        of.any(|(_, handles)| handles.iter().any(|h| h == handle))
    }

    /// The same, a line for each person, for a refusal.
    pub(super) fn who_may_be_whom(&self) -> Vec<String> {
        let here = self.own_people_here().into_iter();
        here.map(|(id, handles)| format!("{id}, who is one of {}", handles.join(", ")))
            .collect()
    }

    /// One of the creatures the scene's file has for the pack's `person` turns out to be them. The
    /// first who gave up is them already: a person has one body.
    pub(super) async fn is_own(&self, handle: &str, person: &str) -> Outcome {
        if let Some(missing) = self.in_scene(handle).await? {
            return Ok(missing);
        }
        if let Err(why) = self.game.with(|s| s.met.turns_out(person, handle)) {
            return Ok(ToolOutcome::refused(true, &why));
        }
        let name = self.game.with(|s| {
            let mut npcs = s.names.people.npcs.iter();
            let named = npcs.find(|n| n.id == person).map(|n| n.names.clone());
            let name = named.and_then(|names| names.into_iter().next());
            let name = name.unwrap_or_else(|| person.to_owned());
            s.names.learn(handle, &name);
            let line = format!("{handle} is {person} from now on");
            s.log(RecordKind::System, &line, "table", About::default());
            name
        });
        Ok(ToolOutcome::ok(&format!("{handle} is {name} from now on")))
    }

    /// A creature that stands here turns out to be somebody with a name of their own.
    pub async fn is_somebody(&self, handle: &str, forms: &[String]) -> Outcome {
        if let Some(missing) = self.in_scene(handle).await? {
            return Ok(missing);
        }
        let already = self.with(|d| {
            let mut of = d.person_of.iter();
            of.find(|(h, _)| h == handle).map(|(_, who)| who.clone())
        });
        let is_one = self
            .game
            .with(|s| s.names.people.npcs.iter().any(|n| n.id == handle));
        let met = || self.game.with(|s| s.met.who_is(handle).map(str::to_owned));
        let already = already.or(is_one.then(|| handle.to_string()));
        if let Some(who) = already.or_else(met) {
            return Ok(ToolOutcome::refused(
                true,
                &format!("{handle} is {who} already: a person has one name."),
            ));
        }
        let (id, names) = match self.newcomer(forms).await? {
            Ok(new) => new,
            Err(refused) => return Ok(refused),
        };
        self.with(|d| d.person_of.push((handle.into(), id.clone())));
        let named = names.first().cloned().unwrap_or_default();
        self.keeps_somebody(MadeUp {
            id: id.clone(),
            names,
            look: None,
            entry: None,
        });
        self.game.with(|s| {
            s.names.learn(handle, &named);
            s.met.is_body(&id, handle);
        });
        Ok(ToolOutcome::ok(&format!(
            "{handle} is {named} from now on, a person of this story: bring them into another scene with person {id}"
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::id_of;

    #[test]
    fn a_name_makes_a_plain_id() {
        let ids = ["Jory Pell", "Марта", "Щука Ёжик", "О'Нил", "Zoë", "李"];
        let ids = ids.map(id_of);
        assert_eq!(
            ids,
            [
                "jory_pell",
                "marta",
                "schuka_ezhik",
                "o_nil",
                "zo",
                "somebody"
            ]
        );
    }
}
