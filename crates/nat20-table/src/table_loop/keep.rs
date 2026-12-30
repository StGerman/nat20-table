//! The exact save, written between two beats (saves design §3): nothing of the game is held in a
//! running function then, so what the table's parts hold is the whole of it.

use std::collections::BTreeMap;
use std::sync::atomic::Ordering;

use crate::agents::WakeError;
use crate::save::{ENGINE_LOG, Save, keeps, length};
use crate::suggest::Suggester;
use crate::transcript::TranscriptRecord;

use super::{Book, LoopState, TableLoop};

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

impl TableLoop {
    /// Keeps the table as it stands between two beats. The next question to the player waits
    /// until the save is written: [`TableLoop::delivered`]. A run that ended keeps nothing: its
    /// last save is the beat before.
    pub(super) async fn keep(&self) -> Result<(), WakeError> {
        let saves = self.saves && !self.ended();
        let Some(dir) = self.run_dir.as_ref().filter(|_| saves) else {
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
        let mut agents = save.agents;
        for agent in &self.agents {
            let handle = &agent.handle().0;
            let kept = agents.remove(handle);
            agent.take_back(kept.ok_or_else(|| format!("the save has no {handle}"))?)?;
        }
        let dm = agents.remove("dm").ok_or("the save has no Narrator")?;
        self.dm.take_back(dm)?;
        if let Some(handle) = agents.keys().next() {
            return Err(format!("{handle} of the save is not at this table"));
        }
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
}
