//! What Swift sees of this crate, on tokio threads of its own.

use std::sync::{Arc, LazyLock};

use nat20_runtime::{Heard, LineError, TableAddress, TableWindow, Ways};
use tokio::{runtime::Runtime, sync::mpsc};
use tokio_util::sync::{CancellationToken, DropGuard};

use crate::table::{PhoneTable, TableLink};

/// Four agents, a seat and a few pictures mostly wait: two threads carry them.
static TOKIO: LazyLock<Runtime> = LazyLock::new(|| {
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .thread_name("nat20-phone")
        .enable_all()
        .build()
        .expect("the OS gives threads")
});

/// The bridge. Its comments are plain ones because swift-bridge reads no others on a callback.
#[swift_bridge::bridge]
pub mod ffi {
    // What a table's link says. An empty `agents` is a table that runs its own. `keep` is the path of
    // a folder of the app's own, with nothing else in it, where the table's agents are kept so they
    // go on after the system took the app away.
    #[swift_bridge(swift_repr = "struct")]
    struct LinkParts {
        peer: String,
        via: String,
        pass: String,
        host: String,
        port: u16,
        table: String,
        seat: String,
        agents: String,
        keep: String,
    }

    extern "Swift" {
        // Hears one wire, from any thread, in order.
        type Ear;
        // A frame.
        fn heard(self: &Ear, text: String);
        // The wire's end, once and last: its close code, or -1 when it dropped or never opened.
        fn ended(self: &Ear, code: i32);

        // Takes one picture.
        type Basket;
        // The table's answer: a status of 0 when none came; an empty `etag` when it gave none.
        fn came(self: &Basket, status: u16, etag: String, body: Vec<u8>);
    }

    extern "Rust" {
        type AppTable;
        // The link's table, or nothing when its `peer` or `via` is no address. `leaving` hears only an
        // end: the close code with which the agents left this phone for good.
        fn app_table(link: LinkParts, leaving: Ear) -> Option<AppTable>;
        // The app is in front.
        fn start(self: &AppTable);
        // The app leaves the screen.
        fn rest(self: &AppTable);
        // Why the last dial did not reach the table's server, in English for a developer; empty when
        // it did.
        fn trouble(self: &AppTable) -> String;
        // Opens the seat's wire.
        fn seat(self: &AppTable, ear: Ear) -> AppWire;
        // Opens the relay wire the agents' model calls come on.
        fn calls(self: &AppTable, ear: Ear) -> AppWire;
        // Asks for a picture; an empty `etag` when the app has no older copy.
        fn picture(self: &AppTable, path: String, etag: String, basket: Basket) -> Asking;

        // One open wire. Letting it go closes it.
        type AppWire;
        // Sends a frame; nothing when the wire has ended.
        fn say(self: &AppWire, text: String);

        // A picture on its way. Letting it go stops it.
        type Asking;
    }
}

// SAFETY: a Swift class behind a pointer. The app's `Ear` is `Sendable`, which the Swift compiler
// checks, so it may be called and let go from any thread.
unsafe impl Send for ffi::Ear {}
// SAFETY: as above.
unsafe impl Sync for ffi::Ear {}
// SAFETY: as above.
unsafe impl Send for ffi::Basket {}

/// See [`PhoneTable`].
pub struct AppTable(Arc<PhoneTable>);

/// See `ffi`.
pub struct AppWire {
    say: mpsc::UnboundedSender<String>,
}

/// See `ffi`.
pub struct Asking {
    _stop: DropGuard,
}

fn app_table(link: ffi::LinkParts, leaving: ffi::Ear) -> Option<AppTable> {
    let to = TableAddress::new(&link.peer, &link.via, &link.pass, &link.host, link.port).ok()?;
    let link = TableLink {
        to,
        ways: Ways::Any,
        table: link.table,
        seat: link.seat,
        agents: Some(link.agents).filter(|token| !token.is_empty()),
        keep: link.keep.into(),
    };
    let _tokio = TOKIO.enter();
    let (table, left) = PhoneTable::new(link);
    TOKIO.spawn(async move {
        if let Ok(code) = left.await {
            leaving.ended(code.into());
        }
    });
    Some(AppTable(Arc::new(table)))
}

impl AppTable {
    fn start(&self) {
        let _tokio = TOKIO.enter();
        self.0.start();
    }

    fn rest(&self) {
        self.0.rest();
    }

    fn trouble(&self) -> String {
        self.0.trouble()
    }

    fn seat(&self, ear: ffi::Ear) -> AppWire {
        let table = self.0.clone();
        wire(ear, async move { table.seat().await })
    }

    fn calls(&self, ear: ffi::Ear) -> AppWire {
        let table = self.0.clone();
        wire(ear, async move { Ok(table.calls().await) })
    }

    fn picture(&self, path: String, etag: String, basket: ffi::Basket) -> Asking {
        let table = self.0.clone();
        let stop = CancellationToken::new();
        let stopped = stop.clone();
        TOKIO.spawn(async move {
            let etag = Some(etag.as_str()).filter(|tag| !tag.is_empty());
            let answer = tokio::select! {
                () = stopped.cancelled() => return,
                answer = table.picture(&path, etag) => answer,
            };
            match answer {
                Ok(answer) => {
                    basket.came(answer.status, answer.etag.unwrap_or_default(), answer.body)
                }
                Err(LineError::Refused(status)) => basket.came(status, String::new(), Vec::new()),
                Err(LineError::Lost) => basket.came(0, String::new(), Vec::new()),
            }
        });
        Asking {
            _stop: stop.drop_guard(),
        }
    }
}

impl AppWire {
    fn say(&self, text: String) {
        let _ = self.say.send(text);
    }
}

/// Opens a wire on a task of its own and carries it between Swift and the table until either ends it.
fn wire(
    ear: ffi::Ear,
    opening: impl Future<Output = Result<TableWindow, LineError>> + Send + 'static,
) -> AppWire {
    let (say, mut said) = mpsc::unbounded_channel::<String>();
    TOKIO.spawn(async move {
        tokio::pin!(opening);
        let mut waiting = Vec::new();
        let window = loop {
            tokio::select! {
                window = &mut opening => break window,
                text = said.recv() => match text {
                    Some(text) => waiting.push(text),
                    // Let go before it opened.
                    None => return ear.ended(-1),
                },
            }
        };
        let Ok(TableWindow { say, mut hear }) = window else {
            return ear.ended(-1);
        };
        let saying = async {
            for text in waiting {
                let _ = say.send(text).await;
            }
            while let Some(text) = said.recv().await {
                let _ = say.send(text).await;
            }
            drop(say);
        };
        let hearing = async {
            while let Some(heard) = hear.recv().await {
                match heard {
                    Heard::Text(text) => ear.heard(text),
                    Heard::Closed(code) => return code.map_or(-1, i32::from),
                }
            }
            -1
        };
        tokio::pin!(saying, hearing);
        let code = tokio::select! {
            code = &mut hearing => code,
            // Swift let the wire go: what it said still leaves, and the end is heard.
            () = &mut saying => hearing.await,
        };
        ear.ended(code);
    });
    AppWire { say }
}
