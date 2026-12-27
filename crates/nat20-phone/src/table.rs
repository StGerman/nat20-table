//! One table as the app holds it: its seat, its pictures, and its agents, which think here and whose
//! model calls the app makes with the player's own sign-in.

use std::path::{Path, PathBuf};
use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
};

use nat20_runtime::{
    AgentRuntime, Answer, Heard, LineError, LinkEnd, OUTBOX, Outgoing, RelayHandle, RelayTransport,
    Shelf, TableAddress, TableWindow, Ways, wires,
};
use nat20_seat_contract::{CLOSE_AGENTS_OUTDATED, CLOSE_AGENTS_REPLACED};
use tokio::{
    sync::{Mutex, mpsc, oneshot},
    time::Instant,
};
use tokio_util::sync::{CancellationToken, DropGuard};

use crate::line::{LONGEST_PAUSE, Line, Pause};

/// Frames held between the app and its agents' calls.
const HELD: usize = 64;

/// What a table's link says, read by the app.
#[derive(Debug, Clone)]
pub struct TableLink {
    /// Where its server is.
    pub to: TableAddress,
    /// Which ways to it may be tried.
    pub ways: Ways,
    /// The table's id on that server.
    pub table: String,
    /// The token that opens the seat and the pictures.
    pub seat: String,
    /// The token that runs the table's agents, when a phone runs them.
    pub agents: Option<String>,
    /// A folder of the app's own, with nothing else in it, where the agents are kept so they go on
    /// after the system took the app away.
    pub keep: PathBuf,
}

/// One table, from the link to the day the player leaves it. Made inside a tokio runtime.
pub struct PhoneTable {
    line: Arc<Line>,
    seat: String,
    art: String,
    token: String,
    /// What the agents' calls wait in until the app takes them.
    calls: RelayHandle,
    next: AtomicU64,
    agents: Option<Agents>,
    _stop: DropGuard,
}

/// The table's agents on this phone.
struct Agents {
    runtime: AgentRuntime,
    wire: String,
    /// Held while they are served, so a line that is still ending never meets the next one. Says,
    /// once, that they left for good.
    left: Arc<Mutex<Option<oneshot::Sender<u16>>>>,
}

impl PhoneTable {
    /// The table of `link`, and how its agents leave this phone for good: with the wire's close code,
    /// 4001 when another device runs them now and 4426 when this app is too old for them. Nothing is
    /// dialled before [`PhoneTable::start`].
    pub fn new(link: TableLink) -> (Self, oneshot::Receiver<u16>) {
        let stop = CancellationToken::new();
        let line = Arc::new(Line::new(link.to, link.ways));
        let calls = RelayHandle::spawn(stop.clone());
        let at = format!("/table/{}", link.table);
        let (leave, left) = oneshot::channel();
        let agents = link.agents.map(|token| Agents {
            runtime: agents(
                &line,
                &calls,
                format!("{at}/pack/"),
                token.clone(),
                &link.keep,
            ),
            wire: format!("{at}/agents?relay={token}"),
            left: Arc::new(Mutex::new(Some(leave))),
        });
        let table = PhoneTable {
            line,
            seat: format!("{at}/seat?token={}", link.seat),
            art: format!("{at}/art/"),
            token: link.seat,
            calls,
            next: AtomicU64::new(1),
            agents,
            _stop: stop.drop_guard(),
        };
        (table, left)
    }

    /// The app is in front: the line is kept up and the agents think.
    pub fn start(&self) {
        let Some(stop) = self.line.start() else {
            return;
        };
        if let Some(agents) = &self.agents {
            tokio::spawn(think(
                self.line.clone(),
                agents.runtime.clone(),
                agents.wire.clone(),
                agents.left.clone(),
                stop,
            ));
        }
    }

    /// The app leaves the screen: the line is let go, and the agents wait where they were.
    pub fn rest(&self) {
        self.line.rest();
    }

    /// Why the last dial did not reach the table's server, for whoever looks for the fault. Empty
    /// when it did.
    pub fn trouble(&self) -> String {
        self.line.trouble()
    }

    /// Opens the seat's wire.
    pub async fn seat(&self) -> Result<TableWindow, LineError> {
        self.line.window(&self.seat).await
    }

    /// Asks for a picture the table's data named.
    pub async fn picture(&self, path: &str, etag: Option<&str>) -> Result<Answer, LineError> {
        let path = format!("{}{path}", self.art);
        self.line.get(&path, &self.token, etag).await
    }

    /// The agents' model calls, over the relay wire (`contract/protocol.md` §8) without a network
    /// under it: what the app reads here never left this phone. One reader at a time, the last.
    pub async fn calls(&self) -> TableWindow {
        let conn = self.next.fetch_add(1, Ordering::Relaxed);
        let (out, sent) = mpsc::channel(OUTBOX);
        let (say, said) = mpsc::channel(HELD);
        let (heard, hear) = mpsc::channel(HELD);
        self.calls.connect(conn, out).await;
        tokio::spawn(carry(self.calls.clone(), conn, sent, said, heard));
        TableWindow { say, hear }
    }
}

impl Drop for PhoneTable {
    /// The player left: the line goes, and the agents stop where they are.
    fn drop(&mut self) {
        self.line.rest();
        if let Some(agents) = &self.agents {
            agents.runtime.stop();
        }
    }
}

/// The runtime, its packs fetched over the line, its calls handed to the app and its agents kept in
/// `keep`.
fn agents(
    line: &Arc<Line>,
    calls: &RelayHandle,
    packs: String,
    token: String,
    keep: &Path,
) -> AgentRuntime {
    let shelf = Shelf::new(keep, &token);
    let line = line.clone();
    let packs = Arc::new(move |id: String| {
        let (line, token) = (line.clone(), token.clone());
        let path = format!("{packs}{id}");
        Box::pin(async move {
            match line.get(&path, &token, None).await {
                Ok(answer) if answer.status == 200 => Ok(answer.body),
                Ok(answer) => Err(format!("the table answered {}", answer.status)),
                Err(why) => Err(format!("{why:?}")),
            }
        }) as nat20_runtime::PackBytes
    });
    let own = wires::agent();
    let transport = Arc::new(RelayTransport::new(calls.clone()));
    AgentRuntime::kept((own.version, own.hash), packs, transport, shelf)
}

/// Runs the agents while the app is in front, over one connection after another, until they leave
/// this phone for good.
async fn think(
    line: Arc<Line>,
    runtime: AgentRuntime,
    wire: String,
    left: Arc<Mutex<Option<oneshot::Sender<u16>>>>,
    stop: CancellationToken,
) {
    let mut left = left.lock().await;
    let mut pause = Pause::new();
    while left.is_some() && !stop.is_cancelled() {
        if let Ok(window) = line.window(&wire).await {
            let began = Instant::now();
            let end = serve(&runtime, window).await;
            // A connection that ends at once, again and again, is tried ever more slowly.
            if began.elapsed() > LONGEST_PAUSE {
                pause = Pause::new();
            }
            if let Some(code) = end {
                runtime.stop();
                if let Some(leave) = left.take() {
                    let _ = leave.send(code);
                }
                return;
            }
        }
        tokio::select! {
            () = stop.cancelled() => {}
            () = pause.pass() => {}
        }
    }
}

/// Serves the agents over one connection. Gives the close code when they must not come back.
async fn serve(runtime: &AgentRuntime, window: TableWindow) -> Option<u16> {
    let TableWindow { say, mut hear } = window;
    let (tell, inbox) = mpsc::channel(HELD);
    let hearing = async move {
        while let Some(heard) = hear.recv().await {
            match heard {
                // A runtime that stopped reading closes the wire, and its end is still to be heard.
                Heard::Text(text) => drop(tell.send(text).await),
                Heard::Closed(code) => return code,
            }
        }
        None
    };
    let (end, code) = tokio::join!(runtime.serve(inbox, say), hearing);
    match (end, code) {
        (LinkEnd::Replaced, _) | (_, Some(CLOSE_AGENTS_REPLACED)) => Some(CLOSE_AGENTS_REPLACED),
        (_, Some(CLOSE_AGENTS_OUTDATED)) => Some(CLOSE_AGENTS_OUTDATED),
        // The line dropped, or the pack did not come over it: both are tried again.
        _ => None,
    }
}

/// Carries the relay wire between the hub and the app's reader until either lets go.
async fn carry(
    hub: RelayHandle,
    conn: u64,
    mut sent: mpsc::Receiver<Outgoing>,
    mut said: mpsc::Receiver<String>,
    heard: mpsc::Sender<Heard>,
) {
    let code = loop {
        let texts = tokio::select! {
            text = said.recv() => match text {
                Some(text) => {
                    hub.frame(conn, text).await;
                    continue;
                }
                None => break None,
            },
            sent = sent.recv() => match sent {
                Some(Outgoing::Text(text)) => vec![text],
                Some(Outgoing::Batch(texts)) => texts,
                Some(Outgoing::Close(code, _)) => break Some(code),
                None => break None,
            },
        };
        for text in texts {
            let _ = heard.send(Heard::Text(text)).await;
        }
    };
    hub.gone(conn).await;
    let _ = heard.send(Heard::Closed(code)).await;
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use nat20_runtime::FakeTransport;

    use super::*;

    /// Serves a runtime on a connection that brings `first` and then closes with `code`.
    async fn served(first: &str, code: Option<u16>) -> Option<u16> {
        let own = wires::agent();
        let packs =
            Arc::new(|_| Box::pin(async { Err("none".into()) }) as nat20_runtime::PackBytes);
        let model = Arc::new(FakeTransport::new(|_, _| {
            unreachable!("nothing wakes an agent")
        }));
        let runtime = AgentRuntime::new((own.version, own.hash), packs, model);
        let (say, _said) = mpsc::channel(HELD);
        let (tell, hear) = mpsc::channel(HELD);
        tell.send(Heard::Text(first.into())).await.unwrap();
        tell.send(Heard::Closed(code)).await.unwrap();
        let serving = serve(&runtime, TableWindow { say, hear });
        tokio::time::timeout(Duration::from_secs(5), serving)
            .await
            .expect("the connection is over")
    }

    #[tokio::test]
    async fn the_agents_leave_for_good_only_when_told_so() {
        let stale = r#"{"type":"stale","epoch":2}"#;
        assert_eq!(served(stale, None).await, Some(4001));
        assert_eq!(served("{}", Some(4001)).await, Some(4001));
        assert_eq!(served("{}", Some(4426)).await, Some(4426));
        // The line dropped, or this phone was told off: it comes back.
        assert_eq!(served("{}", None).await, None);
        assert_eq!(served("{}", Some(4400)).await, None);
    }
}
