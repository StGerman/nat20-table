//! The phone's line to its table, kept while the app is in front: dialled, and dialled again when it
//! drops. The seat, the pictures and the agents all ride it.

use std::{
    sync::{Arc, Mutex, MutexGuard, PoisonError},
    time::Duration,
};

use nat20_runtime::{Answer, LineError, TableAddress, TableLine, TableWindow, Ways};
use tokio::{sync::watch, time::timeout};
use tokio_util::sync::{CancellationToken, DropGuard};

/// How long a wire or a picture waits for a line before it is told there is none.
const WAIT: Duration = Duration::from_secs(10);
/// The pause before dialling again: twice as long after each dial that fails, up to the longest.
const FIRST_PAUSE: Duration = Duration::from_millis(500);
pub(crate) const LONGEST_PAUSE: Duration = Duration::from_secs(5);

/// The pause before the next try.
pub(crate) struct Pause(Duration);

impl Pause {
    pub(crate) fn new() -> Self {
        Pause(FIRST_PAUSE)
    }

    pub(crate) async fn pass(&mut self) {
        tokio::time::sleep(self.0).await;
        self.0 = (self.0 * 2).min(LONGEST_PAUSE);
    }
}

/// A line that is kept up between [`Line::start`] and [`Line::rest`].
pub(crate) struct Line {
    to: TableAddress,
    ways: Ways,
    kept: Mutex<Option<Kept>>,
    trouble: Trouble,
}

/// Why the last dial brought no line; empty when it brought one, or before the first.
type Trouble = Arc<Mutex<String>>;

/// One stretch in front. Each has a watch of its own, so a stretch that is still closing its
/// connection says nothing about the next one's.
struct Kept {
    line: watch::Receiver<Option<Arc<TableLine>>>,
    stop: DropGuard,
}

impl Line {
    pub(crate) fn new(to: TableAddress, ways: Ways) -> Self {
        Line {
            to,
            ways,
            kept: Mutex::default(),
            trouble: Trouble::default(),
        }
    }

    fn kept(&self) -> MutexGuard<'_, Option<Kept>> {
        self.kept.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Dials the table and keeps dialling. Gives the token that ends with this stretch, or `None`
    /// when the line is kept already.
    pub(crate) fn start(&self) -> Option<CancellationToken> {
        let mut kept = self.kept();
        if kept.is_some() {
            return None;
        }
        let stop = CancellationToken::new();
        let (tell, line) = watch::channel(None);
        tokio::spawn(keep(
            self.to.clone(),
            self.ways,
            tell,
            self.trouble.clone(),
            stop.clone(),
        ));
        *kept = Some(Kept {
            line,
            stop: stop.clone().drop_guard(),
        });
        Some(stop)
    }

    /// Lets the line go, with a goodbye.
    pub(crate) fn rest(&self) {
        let kept = self.kept().take();
        drop(kept.map(|k| k.stop));
    }

    /// Why the last dial brought no line, for the app's developer screen.
    pub(crate) fn trouble(&self) -> String {
        self.trouble
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// The line now, waited for while it is being dialled.
    async fn now(&self) -> Result<Arc<TableLine>, LineError> {
        let mut line = match &*self.kept() {
            Some(kept) => kept.line.clone(),
            None => return Err(LineError::Lost),
        };
        let line = timeout(WAIT, line.wait_for(Option::is_some)).await;
        // Either the wait ran out, or the app left the screen.
        let line = line.map_err(|_| LineError::Lost)?;
        let line = line.map_err(|_| LineError::Lost)?;
        line.clone().ok_or(LineError::Lost)
    }

    /// Opens the wire at `path`. A line that can't is let go, and the next is dialled.
    pub(crate) async fn window(&self, path: &str) -> Result<TableWindow, LineError> {
        let line = self.now().await?;
        let window = line.window(path).await;
        if matches!(window, Err(LineError::Lost)) {
            line.close().await;
        }
        window
    }

    /// Asks for the file at `path`.
    pub(crate) async fn get(
        &self,
        path: &str,
        token: &str,
        etag: Option<&str>,
    ) -> Result<Answer, LineError> {
        self.now().await?.get(path, token, etag).await
    }
}

/// Keeps one line up until `stop`.
async fn keep(
    to: TableAddress,
    ways: Ways,
    tell: watch::Sender<Option<Arc<TableLine>>>,
    trouble: Trouble,
    stop: CancellationToken,
) {
    let mut pause = Pause::new();
    loop {
        let dialled = tokio::select! {
            () = stop.cancelled() => return,
            dialled = TableLine::dial(&to, ways) => dialled,
        };
        let why = dialled.as_ref().err().map(ToString::to_string);
        *trouble.lock().unwrap_or_else(PoisonError::into_inner) = why.unwrap_or_default();
        if let Ok(line) = dialled {
            pause = Pause::new();
            let line = Arc::new(line);
            tell.send_replace(Some(line.clone()));
            tokio::select! {
                () = stop.cancelled() => {}
                () = line.closed() => {}
            }
            tell.send_replace(None);
            line.close().await;
        }
        tokio::select! {
            () = stop.cancelled() => return,
            () = pause.pass() => {}
        }
    }
}
