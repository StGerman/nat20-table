//! The exact save, written between two beats (saves design §3): nothing of the game is held in a
//! running function then, so what the table's parts hold is the whole of it. And the scene save,
//! written as a scene is about to open, from which a story goes on when its rules have changed.

use std::collections::BTreeMap;
use std::sync::atomic::Ordering;

use nat20_api_contract::{CommandResult, Handle, LifeState, State};
use serde_json::{Value, json};

use crate::agents::WakeError;
use crate::save::{ENGINE_LOG, SCENE_FORMAT, Save, SavedBy, SceneSave, keeps, length};
use crate::suggest::Suggester;
use crate::transcript::{RecordKind, TranscriptRecord};

use super::{Book, LoopState, PathBuf, TableLoop};

keeps!(LoopState {
    story: [
        // The run's report, and what the player chose for the whole of it.
        suggest_off,
        player_turns,
        talk_rounds,
        reactions,
        fight_rounds,
        fights_over,
        lost_turns,
        scene_times,
        first_day,
        last_day,
        start_xp,
    ],
    scene: [
        top,
        picks,
        last_options,
        hero_sources,
        revealed_told,
        senses_told,
        list_data,
        dm_backlog,
        carried,
        slept,
        reacted_in,
        doer,
        open_turn,
        quiet_rounds,
        still_rounds,
        truce_asked,
        failed_in_a_row,
        explore_rounds,
        offline_wakes,
        failed_wake,
        dm_wake_failed,
        fight_names_seen,
        card_list,
        journey_end,
        settled_later,
        arrival_opened,
        open_later,
        who_stands,
        who_untold,
        framed,
        own_move,
        falls,
        fell_settled,
        fell_line,
        card_asked,
        level_choice,
        places,
        starts_again,
    ],
    not_saved: [
        // Model wakes in flight: a reaction not yet spoken is lost with the process.
        busy, waiting_on,
    ],
});

keeps!(Book {
    story: [scenes, passed],
    scene: [passed_since],
    not_saved: [],
});

/// What the Narrator is told of a scene that starts again.
const STARTS_AGAIN: &str = "This scene starts again from its beginning, because the game has changed since the party last played: whatever happened in it before did not happen. The party has rested. Nobody they brought in from an earlier scene, a prisoner or a guest, is here with them.";

impl TableLoop {
    /// Where the story is saved; nowhere when nobody comes back to it.
    pub(super) fn saved_in(&self) -> Option<&PathBuf> {
        self.run_dir.as_ref().filter(|_| self.saves)
    }

    /// Keeps the table as it stands between two beats. The next question to the player waits
    /// until the save is written: [`TableLoop::delivered`]. A run that ended keeps nothing: its
    /// last save is the beat before.
    pub(super) async fn keep(&self) -> Result<(), WakeError> {
        let Some(dir) = self.saved_in().filter(|_| !self.ended()) else {
            return Ok(());
        };
        // A line called out in a fight comes from a task of its own: the engine is held still, and
        // the table's state is read and sent in one hold of its lock, so what the save says and
        // how long it says the record is are of one moment.
        let _still = self.game.engine.still().await;
        let mut save = self.kept().map_err(WakeError::Failed)?;
        // Measured here: the engine's log runs ahead of the writer, who measures the rest.
        let logged = length(dir, ENGINE_LOG);
        save.record.insert(ENGINE_LOG.into(), logged);
        self.table(|s| {
            save.table = s.kept()?;
            s.keep(dir.clone(), save);
            Ok(())
        })
        .map_err(WakeError::Failed)
    }

    /// Keeps the start of the scene that has just loaded: nobody has done anything in it yet, so
    /// nothing happens twice when it starts again. The story still has its exact save when this
    /// one can't be written, so the run goes on and says so.
    pub(super) async fn keep_scene(&self) -> Result<(), WakeError> {
        let Some(dir) = self.saved_in() else {
            return Ok(());
        };
        let kept = self.scene_kept().await?.and_then(|save| save.write(dir));
        if let Err(why) = kept {
            let line = format!("the scene's start was not saved: {why}");
            self.log(RecordKind::Error, &line, "table", Default::default());
        }
        Ok(())
    }

    /// The story as it stands in this scene; the inner error is why it can't be kept.
    pub(super) async fn scene_kept(&self) -> Result<Result<SceneSave, String>, WakeError> {
        let saved = self.request("dm", json!({"cmd": "save_roster"})).await?;
        let Some(CommandResult::SaveRoster {
            roster,
            scenes: left,
            came_to,
        }) = saved.result
        else {
            let why = saved.error.map(|e| e.message).unwrap_or_default();
            return Ok(Err(format!("the engine gave no roster: {why}")));
        };
        let Some(State::Dm {
            scene_id: Some(scene),
            creatures,
            flags,
            ..
        }) = self.dm_state().await?
        else {
            return Ok(Err("no scene is loaded".into()));
        };
        let seats = self.seats();
        let ours = creatures
            .into_iter()
            .filter(|c| seats.contains(&c.handle))
            .map(|c| (c.handle, c.life_state == LifeState::Dead));
        let (party, is_dead): (Vec<Handle>, Vec<bool>) = ours.unzip();
        let fell = party.iter().zip(is_dead).filter(|(_, dead)| *dead);
        let dead = fell.map(|(handle, _)| handle.clone()).collect();
        Ok(self.kept().map(|kept| SceneSave {
            format: SCENE_FORMAT,
            build: SavedBy::here(),
            scene,
            party,
            dead,
            flags,
            roster,
            left,
            came_to,
            table: kept.table.story,
            turns: kept.turns.story,
            scenes: kept.scenes.story,
            dm_tools: kept.dm_tools.story,
            agents: kept.agents,
        }))
    }

    /// Everyone who plays at the table.
    fn seats(&self) -> Vec<Handle> {
        let human = self.table(|s| s.human.clone());
        self.handles().into_iter().chain(human).collect()
    }

    /// The table, whose first scene is loaded, stands at the start of the scene its story goes on
    /// from. Nobody reads what brought it there: to them the story never left.
    pub(super) async fn stand_again(&self, save: SceneSave) -> Result<(), WakeError> {
        let scene = &save.scene;
        let here = self.dm_state().await?;
        let here = matches!(here, Some(State::Dm { scene_id: Some(here), .. }) if here == *scene);
        // The scene an adventure starts in takes nobody in, and nobody has died before it, unless
        // the party came back to it.
        if !here || !save.dead.is_empty() || !save.left.is_empty() {
            self.dm_tools.starts_again(save.dm_tools.clone())?;
            self.game.engine.skip_all();
            let party: Vec<String> = save.party.iter().map(|h| h.0.clone()).collect();
            let loaded = self.dm_tools.load_scene(scene, Some(&party)).await?;
            if !loaded.ok {
                let why = format!("{scene} didn't load again: {}", loaded.text);
                return Err(WakeError::Failed(why));
            }
        }
        self.dm_tools.take_back_story(save.dm_tools)?;
        self.take_agents_back(save.agents)?;
        self.table(|s| {
            s.take_back_story(save.table)?;
            s.know_made_up();
            Ok::<_, String>(())
        })?;
        self.st(|st| {
            st.take_back_story(save.turns)?;
            // Loading it counts it anew.
            st.scene_times.pop();
            st.starts_again = true;
            Ok::<_, String>(())
        })?;
        self.book(|b| {
            b.take_back_story(save.scenes)?;
            b.scenes.pop();
            Ok::<_, String>(())
        })?;
        let by = save.build;
        self.system(&format!(
            "{scene} starts again: its story was saved by {}",
            by.commit
        ));
        self.table(|s| s.tell_dm(STARTS_AGAIN));
        let words = self.words();
        self.info(words.starts_again_title(), words.starts_again());
        Ok(())
    }

    /// The table as a save has it, its record not yet measured.
    pub(super) fn kept(&self) -> Result<Save, String> {
        let mut agents: BTreeMap<_, _> = self
            .agents
            .iter()
            .map(|a| (a.handle().0.clone(), a.kept()))
            .collect();
        agents.insert("dm".into(), self.dm.kept());
        Ok(Save {
            beat: self.steps.load(Ordering::SeqCst),
            engine: self.game.engine.mark(),
            table: self.table(|s| s.kept())?,
            turns: self.st(|st| st.kept())?,
            scenes: self.book(|b| b.kept())?,
            dm_tools: self.dm_tools.kept()?,
            agents,
            unplayed: Vec::new(),
            offered: self
                .suggester
                .as_ref()
                .map(Suggester::offered)
                .unwrap_or_default(),
            record: BTreeMap::new(),
        })
    }

    /// Puts back what `save` kept, with the transcript's lines up to it: [`TableLoop::run`] then
    /// goes on with the next beat. The agents take back what they carry between sessions and
    /// start new ones.
    pub fn take_back(&self, save: Save, transcript: Vec<TranscriptRecord>) -> Result<(), String> {
        self.take_agents_back(save.agents)?;
        self.table(|s| {
            s.transcript.records = transcript;
            s.take_back(save.table)
        })?;
        self.st(|st| st.take_back(save.turns))?;
        self.book(|b| b.take_back(save.scenes))?;
        self.dm_tools.take_back(save.dm_tools)?;
        if let Some(suggester) = &self.suggester {
            suggester.take_back(save.offered);
        }
        self.steps.store(save.beat, Ordering::SeqCst);
        Ok(())
    }

    /// The player read something of the beat the story was opened without.
    pub(crate) fn say_lost(&self) {
        self.info("", self.words().lost_beat());
    }

    /// Gives each agent back what it carried.
    fn take_agents_back(&self, mut agents: BTreeMap<String, Value>) -> Result<(), String> {
        for agent in &self.agents {
            let handle = &agent.handle().0;
            let kept = agents.remove(handle);
            agent.take_back(kept.ok_or_else(|| format!("the save has no {handle}"))?)?;
        }
        let dm = agents.remove("dm").ok_or("the save has no Narrator")?;
        self.dm.take_back(dm)?;
        match agents.keys().next() {
            Some(handle) => Err(format!("{handle} of the save is not at this table")),
            None => Ok(()),
        }
    }
}
