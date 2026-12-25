//! A game's handle on its engine (TS `engine.ts`): CON-47's engine thread, a session opened on a
//! pack, and an event cursor per reader so each seat is shown each event once. Only the game holds
//! one; agents and the seat never see it.

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, PoisonError};

use nat20_api_contract::{Command, CommandResult, Event, EventKind, Request, Response, V1, Viewer};
use nat20_api_server::Engine;
use serde_json::Value;

use crate::state::{EngineFuture, TableEngine};

/// Called with each request and the engine's answer, in order: the run's `engine-log.jsonl`.
pub type EngineLog = Box<dyn Fn(&Request, &Response) + Send + Sync>;

/// The engine of one game.
pub struct GameEngine {
    engine: Engine,
    log: Option<EngineLog>,
    cursors: Mutex<HashMap<String, u64>>,
    head: AtomicU64,
    /// Where a reader that hasn't read yet starts: 0, or the log head when `skip_all` was called.
    origin: AtomicU64,
    next_id: AtomicU64,
    /// Held across a call: the engine answers one request at a time, so holding it costs nothing,
    /// and each answer's bookkeeping (the log, `head`, the rolls) is done in the engine's order.
    calling: tokio::sync::Mutex<()>,
    /// The seed the session runs on, as the engine logged it.
    pub seed: u32,
    /// Every roll id the engine has reported, so a citation of one it hasn't can be refused.
    pub rolls: Mutex<HashSet<String>>,
}

impl GameEngine {
    /// Starts an engine thread on `pack` (its `scenes/` are the engine's scenes) and opens a session.
    pub async fn start(name: &str, pack: &Path, seed: Option<u32>) -> Result<GameEngine, String> {
        Self::start_with_log(name, pack, seed, None).await
    }

    /// As [`GameEngine::start`], with every request and answer, the new session's first, given to
    /// `log`.
    pub async fn start_with_log(
        name: &str,
        pack: &Path,
        seed: Option<u32>,
        log: Option<EngineLog>,
    ) -> Result<GameEngine, String> {
        Self::start_session(name, pack, seed, None, None, log).await
    }

    /// As [`GameEngine::start_with_log`], with the session at the pack's `site`
    /// (`new_session.site`, ENG-44): deeds are kept, so a person the party killed stays dead in a
    /// later scene.
    pub async fn start_at_site(
        name: &str,
        pack: &Path,
        seed: Option<u32>,
        site: Option<Value>,
        log: Option<EngineLog>,
    ) -> Result<GameEngine, String> {
        Self::start_session(name, pack, seed, site, None, log).await
    }

    /// As [`GameEngine::start_at_site`], with the party a saved roster carries
    /// (`new_session.roster`, API-45) in place of the pack's own characters.
    pub async fn start_with_roster(
        name: &str,
        pack: &Path,
        seed: Option<u32>,
        site: Option<Value>,
        roster: Option<&nat20_api_contract::Roster>,
        log: Option<EngineLog>,
    ) -> Result<GameEngine, String> {
        let roster = roster
            .map(serde_json::to_value)
            .transpose()
            .map_err(|e| e.to_string())?;
        Self::start_session(name, pack, seed, site, roster, log).await
    }

    async fn start_session(
        name: &str,
        pack: &Path,
        seed: Option<u32>,
        site: Option<Value>,
        roster: Option<Value>,
        log: Option<EngineLog>,
    ) -> Result<GameEngine, String> {
        let engine = Engine::spawn_with_data_dir(name, pack.to_path_buf())
            .map_err(|e| format!("the engine thread did not start: {e}"))?;
        let mut game = GameEngine {
            engine,
            log,
            cursors: Mutex::new(HashMap::new()),
            head: AtomicU64::new(0),
            origin: AtomicU64::new(0),
            next_id: AtomicU64::new(1),
            calling: tokio::sync::Mutex::new(()),
            seed: 0,
            rolls: Mutex::new(HashSet::new()),
        };
        let mut new_session = serde_json::json!({"cmd": "new_session", "seed": seed});
        if let Some(site) = site {
            new_session["site"] = site;
        }
        if let Some(roster) = roster {
            new_session["roster"] = roster;
        }
        let command = serde_json::from_value(new_session).map_err(|e| e.to_string())?;
        let session = game.call("dm", command).await?;
        match session.result {
            Some(CommandResult::NewSession { seed, .. }) if session.ok => game.seed = seed,
            _ => {
                let why = session.error.map(|e| e.message).unwrap_or_default();
                return Err(format!("the engine refused a new session: {why}"));
            }
        }
        Ok(game)
    }

    async fn call(&self, viewer: &str, command: Command) -> Result<Response, String> {
        let _turn = self.calling.lock().await;
        let viewer = Viewer(viewer.into());
        let request = Request {
            v: V1::CURRENT,
            id: format!("c-{}", self.next_id.fetch_add(1, Ordering::SeqCst)),
            viewer,
            command,
        };
        let engine = self.engine.clone();
        let logged = self.log.as_ref().map(|_| request.clone());
        let response = tokio::task::spawn_blocking(move || engine.call(request))
            .await
            .map_err(|e| e.to_string())?
            .map_err(|e| e.to_string())?;
        if let (Some(log), Some(request)) = (&self.log, &logged) {
            log(request, &response);
        }
        self.head.store(response.log_head, Ordering::SeqCst);
        let listed = match &response.result {
            Some(CommandResult::Events { events, .. }) => events.as_slice(),
            _ => &[],
        };
        let mut rolls = self.rolls.lock().unwrap_or_else(PoisonError::into_inner);
        for event in response.events.iter().chain(listed) {
            if let EventKind::Roll { roll } = &event.kind {
                rolls.insert(crate::seat_lines::Roll::of(roll).id.to_string());
            }
        }
        drop(rolls);
        Ok(response)
    }

    /// Marks everything logged so far as given to `reader` (a seat that joins late).
    pub fn skip_to(&self, reader: &str, seq: u64) {
        self.cursors
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(reader.into(), seq);
    }

    /// Marks everything logged so far as given to every reader.
    pub fn skip_all(&self) {
        self.origin
            .store(self.head.load(Ordering::SeqCst), Ordering::SeqCst);
        self.cursors
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clear();
    }
}

impl TableEngine for GameEngine {
    fn new_events<'a>(
        &'a self,
        viewer: &'a str,
        reader: &'a str,
    ) -> EngineFuture<'a, Result<Vec<Event>, String>> {
        Box::pin(async move {
            let since = self
                .cursors
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .get(reader)
                .copied()
                .unwrap_or_else(|| self.origin.load(Ordering::SeqCst));
            let command =
                serde_json::from_value(serde_json::json!({"cmd": "events", "since": since}))
                    .map_err(|e| e.to_string())?;
            let response = self.call(viewer, command).await?;
            match response.result {
                Some(CommandResult::Events { events, next, .. }) if response.ok => {
                    self.skip_to(reader, next);
                    Ok(events)
                }
                _ => Err(format!(
                    "events for {viewer} failed: {}",
                    response.error.map(|e| e.message).unwrap_or_default()
                )),
            }
        })
    }

    fn request<'a>(
        &'a self,
        viewer: &'a str,
        command: Command,
    ) -> EngineFuture<'a, Result<Response, String>> {
        Box::pin(self.call(viewer, command))
    }

    fn pass_over(&self, reader: &str, seq: u64) {
        let mut cursors = self.cursors.lock().unwrap_or_else(PoisonError::into_inner);
        let origin = self.origin.load(Ordering::SeqCst);
        let cursor = cursors.entry(reader.into()).or_insert(origin);
        *cursor = seq.max(*cursor);
    }

    fn log_head(&self) -> u64 {
        self.head.load(Ordering::SeqCst)
    }
}
