//! One game's engine on its own OS thread, called in process (CON-47; design
//! `docs/design/rust-table-design.md` §5.3).
//!
//! Core's dice generator is `thread_local!`, so two games that shared a thread would share one
//! generator and one seed. Each [`Engine`] therefore owns a [`Server`] on a thread of its own and
//! takes typed requests on a channel; the caller gets the typed response back on a one-shot reply
//! channel. Nothing crosses as JSON on this hop. A panic inside the engine is caught at this
//! boundary and answered as an `internal` error (a panic midway may already have changed the game); that engine then answers every later request the
//! same way, since its state can no longer be trusted, and the other games go on.

use std::{
    panic::{self, AssertUnwindSafe},
    path::PathBuf,
    sync::mpsc,
    thread,
};

use nat20_api_contract::{Awaiting, ErrorCode, Request, Response, V1};

use crate::{Server, errors, log, paths};

/// One request and where its response goes.
struct Job {
    request: Request,
    reply: mpsc::SyncSender<Response>,
}

/// A handle to one game's engine thread. Dropping every handle ends the thread once it has
/// answered what it was sent.
#[derive(Clone)]
pub struct Engine {
    jobs: mpsc::Sender<Job>,
}

/// The engine thread is gone: it was never started, or the process is ending.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EngineGone;

impl std::fmt::Display for EngineGone {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("the engine thread is gone")
    }
}

impl std::error::Error for EngineGone {}

impl Engine {
    /// Starts an engine thread named `nat20-engine-<name>` that reads scenes from the default
    /// data directory.
    pub fn spawn(name: &str) -> std::io::Result<Self> {
        Self::spawn_with_data_dir(name, paths::data_dir())
    }

    /// Starts an engine thread that reads scenes and stat blocks from `data_dir`; its diagnostic
    /// lines go to stderr.
    pub fn spawn_with_data_dir(name: &str, data_dir: PathBuf) -> std::io::Result<Self> {
        Self::start(name, data_dir, None)
    }

    /// Starts an engine thread that reads scenes and stat blocks from `data_dir` and gives each
    /// of its diagnostic lines (what the stdio server writes to stderr) to `log`. A caught panic's
    /// message goes to `log`; the panic hook's own `thread … panicked at` line stays on stderr.
    pub fn spawn_with_log(name: &str, data_dir: PathBuf, log: log::Sink) -> std::io::Result<Self> {
        Self::start(name, data_dir, Some(log))
    }

    fn start(name: &str, data_dir: PathBuf, sink: Option<log::Sink>) -> std::io::Result<Self> {
        let (jobs, inbox) = mpsc::channel::<Job>();
        thread::Builder::new()
            .name(format!("nat20-engine-{name}"))
            .spawn(move || {
                if let Some(sink) = sink {
                    log::set(sink);
                }
                serve(Server::with_data_dir(data_dir), inbox)
            })?;
        Ok(Self { jobs })
    }

    /// Sends one request and waits for its response. Blocks the calling thread: an async caller
    /// runs it on a blocking task.
    pub fn call(&self, request: Request) -> Result<Response, EngineGone> {
        let (reply, answer) = mpsc::sync_channel(1);
        self.jobs
            .send(Job { request, reply })
            .map_err(|_| EngineGone)?;
        answer.recv().map_err(|_| EngineGone)
    }
}

/// The engine thread's loop: one request at a time, in the order they came.
fn serve(mut server: Server, inbox: mpsc::Receiver<Job>) {
    let mut broken = false;
    // The log head and the turn after the last request that ran, so an error answer keeps them.
    // Read from the server, not from the response: a replayed request id answers a stored one.
    let mut last = (0, Awaiting::Idle);
    for Job { request, reply } in inbox {
        let id = request.id.clone();
        let response = if broken {
            internal(
                id,
                "The engine stopped after an earlier bug; start a new game.",
                &last,
            )
        } else {
            match panic::catch_unwind(AssertUnwindSafe(|| server.handle(request))) {
                Ok(response) => {
                    last = server.head();
                    response
                }
                Err(payload) => {
                    broken = true;
                    let what = payload
                        .downcast_ref::<&str>()
                        .map(|s| (*s).to_owned())
                        .or_else(|| payload.downcast_ref::<String>().cloned())
                        .unwrap_or_else(|| "no message".to_owned());
                    crate::log::log_line!("nat20 engine: panic answered as internal: {what}");
                    internal(id, "The engine hit a bug.", &last)
                }
            }
        };
        // A caller that stopped waiting is no reason to stop the game.
        let _ = reply.send(response);
    }
}

/// An `internal` error with no events, for a request the engine could not answer; `last` is the
/// log head and the awaiting after the last request that ran.
fn internal(id: String, message: &str, last: &(u64, Awaiting)) -> Response {
    Response {
        v: V1::CURRENT,
        id: Some(id),
        ok: false,
        result: None,
        error: Some(errors::error(ErrorCode::Internal, message)),
        events: Vec::new(),
        awaiting: last.1.clone(),
        log_head: last.0,
    }
}
