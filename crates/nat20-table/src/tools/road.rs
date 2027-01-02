//! The road and the end of the story are the Narrator's (AGT-220; design
//! `trust-the-narrator-design.md` §3, decision 0182): any scene loads, in any order; a scene the
//! party passes by may be carried into the one being played; the story ends where the human and
//! the Narrator say. What the table still asks for, it asks once.

use std::collections::HashMap;

use super::*;

/// What the table keeps of a scene the party left, beside the engine's own record of it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct LeftAs {
    /// Who its variant stood there (API-98), in the Narrator's own text.
    who: Option<String>,
    /// Which creature came to be which person.
    person_of: Vec<(String, String)>,
}

/// Why the story ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EndReason {
    /// It is told to its end.
    Finished,
    /// The human turned the adventure down and leaves it there (AGT-195).
    TurnedDown,
}

/// What an opening says of a scene the party has been in.
pub(crate) const BEEN_HERE: &str = "The party has been in this scene before, and it stands as they left it: whoever get_state shows is who is here now. Don't place again those its text lists, and don't tell its opening again: tell what they come back to.";

impl DmInner {
    /// The scene being left keeps who stood in it, and `to`, loaded, has back what it kept.
    /// `again`: the party has been there.
    pub(super) fn walks(&mut self, to: &str, again: bool, carried: &[String]) {
        if let Some(from) = self.loaded.replace(to.into()).filter(|from| from != to) {
            let who = self.who_here.take().filter(|(of, _)| *of == from);
            let kept = LeftAs {
                who: who.map(|(_, who)| who),
                person_of: self.person_of.clone(),
            };
            self.left_as.insert(from, kept);
        }
        scene_begins(self, carried);
        self.returned = again;
        let Some(kept) = self.left_as.get(to).filter(|_| again) else {
            return;
        };
        for (handle, person) in &kept.person_of {
            if !self.person_of.iter().any(|(_, p)| p == person) {
                self.person_of.push((handle.clone(), person.clone()));
            }
        }
        self.who_here = kept.who.clone().map(|who| (to.into(), who));
    }
}

impl DmTools {
    /// Whether the party has been in the scene being played before.
    pub(crate) fn returned(&self) -> bool {
        self.with(|d| d.returned)
    }

    /// The text scenes whose people may come to be somebody here: the one being played, and those
    /// carried into it.
    pub(super) fn texts_here(&self) -> Vec<TextSceneTerms> {
        let Some(scene) = self.current() else {
            return Vec::new();
        };
        let carried = self.with(|d| d.carried.get(&scene).cloned().unwrap_or_default());
        let texts = self.passes.as_ref().map(|p| &p.text_scenes);
        let all = std::iter::once(&scene).chain(&carried);
        all.filter_map(|id| texts?.get(id).cloned()).collect()
    }

    /// The terms that name `person`: the scene's being played, else any other's (rule R4).
    pub(super) fn text_of(&self, person: &str) -> Option<TextSceneTerms> {
        let names = |t: &TextSceneTerms| t.here.iter().chain(&t.later).any(|p| p == person);
        let here = self.text_scene().filter(names);
        here.or_else(|| {
            let texts = &self.passes.as_ref()?.text_scenes;
            texts.values().find(|t| names(t)).cloned()
        })
    }

    /// The refusal of a load of the scene being played: the engine would start the visit over, its
    /// foes alive and its people where they stood.
    pub(super) fn stands_in(&self, target: &str) -> Option<ToolOutcome> {
        self.with(|d| d.loaded.as_deref() == Some(target))
            .then(|| not_now(&format!("the party is in {target} already")))
    }

    /// The scenes another pack counts on that were neither played nor carried, when `target` is
    /// this pack's last one and a pack follows it (rule R9).
    pub(super) fn finale_waits(&self, target: &str) -> Option<ToolOutcome> {
        let passes = self.passes.as_ref()?;
        if !passes.road.followed || passes.finale.as_deref() != Some(target) {
            return None;
        }
        let missed = self.with(|d| {
            if d.played.contains(target) {
                return Vec::new();
            }
            let missed = passes.road.scenes.iter().filter(|s| *s != target);
            missed
                .filter(|s| !d.played.contains(*s) && !passes.instead.contains_key(*s))
                .cloned()
                .collect()
        });
        (!missed.is_empty()).then(|| {
            not_now(&format!(
                "another story follows this one and counts on what happens before {target}: {} was neither played nor carried. Load it, or carry it into this scene with carry_scene; or, when the human has turned the adventure down for good, call end_adventure with reason turned_down",
                missed.join(", ")
            ))
        })
    }

    /// Somebody `target` has only if they come along (`on_load_with`, or a creature's `with`) is
    /// here, free and on their feet, and the load does not name them: the table asks once.
    pub(super) async fn left_by_mistake(
        &self,
        target: &str,
        party: &[String],
    ) -> Result<Option<ToolOutcome>, String> {
        let passes = self.passes.as_ref();
        let Some(people) = passes.and_then(|p| p.road.come_along.get(target)) else {
            return Ok(None);
        };
        if self.with(|d| d.along_asked.contains(target)) {
            return Ok(None);
        }
        let state = self.dm_state_value().await?.unwrap_or_default();
        let free = |person: &&String| {
            creatures(&state).any(|c| {
                (c["handle"] == person.as_str() || c["npc"] == person.as_str())
                    && !party.iter().any(|p| c["handle"] == p.as_str())
                    && c["life_state"] == "conscious"
                    && !items(&c["in_plain_sight"]).any(|s| s["kind"] == "bound")
            })
        };
        let left: Vec<&str> = people.iter().filter(free).map(String::as_str).collect();
        if left.is_empty() {
            return Ok(None);
        }
        self.with(|d| d.along_asked.insert(target.into()));
        Ok(Some(not_now(&format!(
            "{} is here, free and on their feet, and is in {target} only if they come along. Do they come, or do they stay? Name them in party if they come, and call load_scene again; called again as it is, they stay",
            left.join(", ")
        ))))
    }

    /// The party passed a scene by, and the Narrator carries it to where they went (rule R7): its
    /// checks and endings work in the scene being played, and it counts as played.
    pub async fn carry_scene(&self, scene_id: &str) -> Outcome {
        let cmd = json!({"cmd": "carry_scene", "scene_id": scene_id});
        let here = self.current();
        let carried = self
            .send(cmd, |r| {
                self.with(|d| {
                    d.played.insert(scene_id.into());
                    let here = d.carried.entry(here.clone().unwrap_or_default());
                    here.or_default().push(scene_id.into());
                });
                match &r.result {
                    Some(CommandResult::CarryScene { state }) => format_dm_state(state),
                    _ => String::new(),
                }
            })
            .await?;
        if !carried.ok {
            return Ok(carried);
        }
        let texts = self.passes.as_ref().map(|p| &p.text_scenes);
        let stands = texts.and_then(|t| t.get(scene_id)).map(|t| &t.stands);
        let who: Vec<&str> = stands
            .into_iter()
            .flat_map(HashMap::values)
            .map(String::as_str)
            .collect();
        let who = if who.is_empty() {
            String::new()
        } else {
            format!(
                "\nWho is in it is one of these, whichever fits what happened:\n{}",
                who.join("\n---\n")
            )
        };
        Ok(ToolOutcome {
            text: format!(
                "{scene_id} is played here from now on: read its page in the adventure again. Its checks and its endings work in this scene, and nobody and nothing of it stands here until you bring it. The party need not go there any more.{who}\n{}",
                carried.text
            ),
            ..carried
        })
    }

    /// Why the story can't end here with `finished` yet, if it can't (rules R5 and R9). Before the
    /// last scene the human is asked once whether they are done; a table nobody sits at plays to
    /// its last scene.
    pub(super) async fn not_over_yet(&self) -> Result<Option<ToolOutcome>, String> {
        let finale = self.passes.as_ref().and_then(|p| p.finale.clone());
        let Some(finale) = finale else {
            return Ok(None);
        };
        if self.current().as_ref() == Some(&finale) || self.party_down().await? {
            return Ok(None);
        }
        let followed = self.passes.as_ref().is_some_and(|p| p.road.followed);
        if followed {
            return Ok(Some(not_now(&format!(
                "another story follows this one, so it is finished only after its last scene, {finale}: go there with load_scene first, or say turned_down when the human has turned the adventure down for good"
            ))));
        }
        let Some(human) = self.human() else {
            return Ok(Some(not_now(&format!(
                "no human sits here to say they are done: the adventure ends after its last scene, {finale}; go there with load_scene first"
            ))));
        };
        let said = self.game.with(|s| {
            let lines = s.transcript.records.iter();
            lines.filter(|r| r.human == Some(true)).count()
        });
        let asked = self.with(|d| *d.done_asked.get_or_insert(said));
        if said > asked {
            return Ok(None);
        }
        Ok(Some(not_now(&format!(
            "{finale} is still ahead. Ask {} once whether they are done here (ask_human), naming what is left open; if they are, call end_adventure again, and if not, play on",
            human.0
        ))))
    }
}
