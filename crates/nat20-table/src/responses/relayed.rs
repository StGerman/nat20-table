//! The relay hub as a session's transport: the calls the table's sessions compose go to the
//! player's phone, which makes them (TS `RelayHub.transport()`).

use serde_json::Value;
use tokio::sync::watch;
use tokio_util::sync::CancellationToken;

use nat20_runtime::{CallEnd, ResponsesCall, Transport, call_pair};

use crate::relay::{RelayHandle, RelayState};

/// The relay hub as a transport: calls go to the phone and are held
/// while no phone is here, signed in.
pub struct RelayTransport {
    relay: RelayHandle,
    held: watch::Receiver<bool>,
}

impl RelayTransport {
    /// A transport over `relay`. Called inside a tokio runtime.
    pub fn new(relay: RelayHandle) -> Self {
        let mut state = relay.state();
        let ready = |s: RelayState| s == RelayState::Ready;
        let (held_tx, held) = watch::channel(!ready(*state.borrow()));
        tokio::spawn(async move {
            while state.changed().await.is_ok() {
                let now = !ready(*state.borrow_and_update());
                held_tx.send_if_modified(|was| std::mem::replace(was, now) != now);
                if held_tx.is_closed() {
                    break;
                }
            }
            // The hub is gone (the table stopped): nothing holds a call any more, so a waiting
            // turn goes on, finds no relay and ends, rather than wait for a phone forever.
            held_tx.send_if_modified(|was| std::mem::replace(was, false));
        });
        RelayTransport { relay, held }
    }
}

impl Transport for RelayTransport {
    fn post(&self, body: &Value, cancel: CancellationToken) -> ResponsesCall {
        let (items, done, call) = call_pair();
        let relay = self.relay.clone();
        let body = body.as_object().cloned().unwrap_or_default();
        tokio::spawn(async move {
            // A call cut before it went out never reaches the phone.
            if cancel.is_cancelled() {
                let _ = done.send(CallEnd::of(0, None));
                return;
            }
            let Some(mut sent) = relay.call(body).await else {
                let _ = done.send(CallEnd::of(0, None));
                return;
            };
            loop {
                tokio::select! {
                    () = cancel.cancelled() => {
                        relay.cancel(&sent.id).await;
                        let _ = done.send(CallEnd::of(0, None));
                        return;
                    }
                    item = sent.items.recv() => match item {
                        Some(item) => { let _ = items.send(item); }
                        None => break,
                    },
                }
            }
            drop(items);
            let end = sent.done.await.map_or(CallEnd::of(0, None), |end| CallEnd {
                status: end.status,
                code: end.code,
                ..CallEnd::default()
            });
            let _ = done.send(end);
        });
        call
    }

    fn held(&self) -> Option<watch::Receiver<bool>> {
        Some(self.held.clone())
    }
}
