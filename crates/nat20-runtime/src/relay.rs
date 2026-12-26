//! The relay hub actor (TS `game/src/relay-wire/hub.ts`, CON-34, CON-36): the table's end of the
//! relay wire. It owns the one relay socket and every model call in flight. A relay that drops
//! fails nothing: its calls wait, with no time limit, and go out again, same id and body, to the
//! next relay that says a good `hello` (a locked phone is a pause, never an end). A cancelled call
//! is never sent again. The Responses session (CON-50) posts through [`RelayHandle::call`].

use std::{collections::BTreeMap, time::Duration};

use nat20_seat_contract::{CLOSE_RELAY_REFUSED, CLOSE_RELAY_REPLACED, DeviceMessage, TableMessage};
use serde_json::{Map, Value};
use tokio::sync::{mpsc, oneshot, watch};
use tokio_util::sync::CancellationToken;

#[cfg(test)]
use crate::socket::OUTBOX;
use crate::{
    socket::{Outbox, Outgoing},
    transport::{CallEnd, CallItem, ResponsesCall, Transport, call_pair},
    wires,
};

/// How long a new relay has to say `hello`.
const HELLO: Duration = Duration::from_secs(5);

/// What the table waits on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RelayState {
    /// Nothing waits on the phone, though none is here.
    Idle,
    /// A call waits for a phone.
    Waiting,
    /// A phone is here and signed in.
    Ready,
    /// A phone is here but signed out of ChatGPT; calls wait for its sign-in.
    SignedOut,
}

/// One call in flight, as its caller holds it.
pub struct Call {
    /// The call's id.
    pub id: String,
    /// The payloads as they come.
    pub items: mpsc::UnboundedReceiver<CallItem>,
    /// How it ended.
    pub done: oneshot::Receiver<CallEnd>,
}

enum RelayMsg {
    Connect {
        conn: u64,
        out: Outbox,
    },
    Frame {
        conn: u64,
        text: String,
    },
    Gone {
        conn: u64,
    },
    HelloLate {
        conn: u64,
    },
    Call {
        body: Map<String, Value>,
        reply: oneshot::Sender<Call>,
    },
    Cancel {
        id: String,
    },
}

/// The handle to a table's relay hub. Cheap to clone.
#[derive(Clone)]
pub struct RelayHandle {
    tx: mpsc::Sender<RelayMsg>,
    state: watch::Receiver<RelayState>,
}

impl RelayHandle {
    /// Starts the hub; it ends when `stop` is cancelled or every handle is dropped, and every
    /// call still open ends with status 0.
    pub fn spawn(stop: CancellationToken) -> Self {
        let (tx, rx) = mpsc::channel(256);
        let (state_tx, state) = watch::channel(RelayState::Idle);
        tokio::spawn(
            Hub {
                tx: tx.downgrade(),
                state: state_tx,
                relay: None,
                welcomed: BTreeMap::new(),
                signed_out: false,
                calls: BTreeMap::new(),
                next: 0,
            }
            .run(rx, stop),
        );
        Self { tx, state }
    }

    /// What the table waits on, as it changes.
    pub fn state(&self) -> watch::Receiver<RelayState> {
        self.state.clone()
    }

    /// Hands one Responses body to the phone; it is held while no phone is here.
    pub async fn call(&self, body: Map<String, Value>) -> Option<Call> {
        let (reply, call) = oneshot::channel();
        self.tx.send(RelayMsg::Call { body, reply }).await.ok()?;
        call.await.ok()
    }

    /// Aborts a call: the phone is told, and it ends with status 0.
    pub async fn cancel(&self, id: &str) {
        let _ = self.tx.send(RelayMsg::Cancel { id: id.to_owned() }).await;
    }

    /// A device's socket arrived. Called by the server.
    pub async fn connect(&self, conn: u64, out: Outbox) {
        let _ = self.tx.send(RelayMsg::Connect { conn, out }).await;
    }

    /// A text frame from that device.
    pub async fn frame(&self, conn: u64, text: String) {
        let _ = self.tx.send(RelayMsg::Frame { conn, text }).await;
    }

    /// That device's socket closed.
    pub async fn gone(&self, conn: u64) {
        let _ = self.tx.send(RelayMsg::Gone { conn }).await;
    }
}

struct Open {
    body: Map<String, Value>,
    items: mpsc::UnboundedSender<CallItem>,
    done: oneshot::Sender<CallEnd>,
    sent: bool,
}

struct Hub {
    /// For the hello timers; weak, so the hub still ends when every handle is dropped.
    tx: mpsc::WeakSender<RelayMsg>,
    state: watch::Sender<RelayState>,
    /// The device that said a good `hello`.
    relay: Option<(u64, Outbox)>,
    /// Sockets still to say `hello`.
    welcomed: BTreeMap<u64, Outbox>,
    signed_out: bool,
    calls: BTreeMap<String, Open>,
    next: u64,
}

impl Hub {
    async fn run(mut self, mut rx: mpsc::Receiver<RelayMsg>, stop: CancellationToken) {
        while let Some(message) = tokio::select! {
            () = stop.cancelled() => None,
            message = rx.recv() => message,
        } {
            self.handle(message);
        }
        for (_, call) in std::mem::take(&mut self.calls) {
            let _ = call.done.send(CallEnd::of(0, None));
        }
        if let Some((_, out)) = self.relay.take() {
            let _ = out.try_send(Outgoing::Close(1001, "the table stopped"));
        }
    }

    fn ready(&self) -> bool {
        self.relay.is_some() && !self.signed_out
    }

    fn tell(&self, state: RelayState) {
        self.state.send_if_modified(|now| {
            let changed = *now != state;
            *now = state;
            changed
        });
    }

    fn handle(&mut self, message: RelayMsg) {
        match message {
            RelayMsg::Connect { conn, out } => {
                self.welcomed.insert(conn, out);
                let tx = self.tx.clone();
                tokio::spawn(async move {
                    tokio::time::sleep(HELLO).await;
                    if let Some(tx) = tx.upgrade() {
                        let _ = tx.send(RelayMsg::HelloLate { conn }).await;
                    }
                });
            }
            RelayMsg::HelloLate { conn } => {
                if let Some(out) = self.welcomed.remove(&conn) {
                    let _ = out.try_send(Outgoing::Close(CLOSE_RELAY_REFUSED, "no hello"));
                }
            }
            RelayMsg::Frame { conn, text } => self.received(conn, &text),
            RelayMsg::Gone { conn } => {
                self.welcomed.remove(&conn);
                if self.relay.as_ref().is_some_and(|(c, _)| *c == conn) {
                    self.lost_relay();
                }
            }
            RelayMsg::Call { body, reply } => {
                self.next += 1;
                let id = format!("c{}", self.next);
                let (items_tx, items) = mpsc::unbounded_channel();
                let (done_tx, done) = oneshot::channel();
                self.calls.insert(
                    id.clone(),
                    Open {
                        body,
                        items: items_tx,
                        done: done_tx,
                        sent: false,
                    },
                );
                if self.ready() {
                    self.dispatch(&id);
                } else {
                    self.tell(if self.signed_out {
                        RelayState::SignedOut
                    } else {
                        RelayState::Waiting
                    });
                }
                let _ = reply.send(Call { id, items, done });
            }
            RelayMsg::Cancel { id } => {
                if let Some(call) = self.calls.get(&id) {
                    if call.sent && !self.signed_out {
                        self.send(&TableMessage::Cancel { id: id.clone() });
                    }
                    self.finish(&id, CallEnd::of(0, None));
                }
            }
        }
    }

    fn received(&mut self, conn: u64, text: &str) {
        let message = serde_json::from_str::<DeviceMessage>(text)
            .ok()
            .filter(well_formed);
        let current = self.relay.as_ref().is_some_and(|(c, _)| *c == conn);
        if let Some(out) = self.welcomed.remove(&conn) {
            // The first message of a socket must be a good `hello`.
            match message {
                Some(DeviceMessage::Hello { wire, hash }) if good(wire, &hash) => {
                    self.welcome(conn, out)
                }
                _ => {
                    let _ = out.try_send(Outgoing::Close(CLOSE_RELAY_REFUSED, "wrong hello"));
                }
            }
            return;
        }
        if !current {
            return;
        }
        let Some(message) = message else {
            return self.close_relay(CLOSE_RELAY_REFUSED, "not a relay message");
        };
        match message {
            DeviceMessage::Event { id, data } => {
                if let Some(call) = self.calls.get(&id) {
                    let _ = call.items.send(CallItem::Data(data));
                }
            }
            DeviceMessage::Done { id, status, code } => {
                self.finish(&id, CallEnd::of(status, code.as_deref()))
            }
            DeviceMessage::SignedOut {} => {
                if !self.signed_out {
                    self.signed_out = true;
                    self.tell(RelayState::SignedOut);
                }
            }
            // A `hello` again on the same socket: the phone signed in again.
            DeviceMessage::Hello { wire, hash } if self.signed_out => {
                if good(wire, &hash) {
                    let out = self.relay.take().expect("the current relay").1;
                    self.welcome(conn, out);
                } else {
                    self.close_relay(CLOSE_RELAY_REFUSED, "wrong hello");
                }
            }
            DeviceMessage::Hello { .. } => {}
        }
    }

    fn close_relay(&mut self, code: u16, why: &'static str) {
        if let Some((_, out)) = &self.relay {
            let _ = out.try_send(Outgoing::Close(code, why));
        }
    }

    /// A good `hello`: this device is the relay, the one before it is replaced, and every call
    /// open goes out again.
    fn welcome(&mut self, conn: u64, out: Outbox) {
        if let Some((before, old)) = self.relay.take()
            && before != conn
        {
            let _ = old.try_send(Outgoing::Close(
                CLOSE_RELAY_REPLACED,
                "another relay took this table",
            ));
        }
        self.relay = Some((conn, out));
        self.signed_out = false;
        self.send(&TableMessage::Welcome {});
        self.tell(RelayState::Ready);
        let ids: Vec<String> = self.calls.keys().cloned().collect();
        for id in ids {
            self.dispatch(&id);
        }
    }

    /// Sends a call to the relay; a call sent before restarts its reader.
    fn dispatch(&mut self, id: &str) {
        let Some(call) = self.calls.get_mut(id) else {
            return;
        };
        if call.sent {
            let _ = call.items.send(CallItem::Restart);
        }
        call.sent = true;
        let message = TableMessage::Call {
            id: id.to_owned(),
            body: call.body.clone(),
        };
        self.send(&message);
    }

    fn finish(&mut self, id: &str, end: CallEnd) {
        if let Some(call) = self.calls.remove(id) {
            let _ = call.done.send(end);
        }
        // The last call that waited for a phone ended without one; a signed-out phone keeps its
        // line, since it still needs a sign-in.
        if self.calls.is_empty() && !self.ready() && !self.signed_out {
            self.tell(RelayState::Idle);
        }
    }

    fn send(&mut self, message: &TableMessage) {
        if let Some((_, out)) = &self.relay {
            let text = serde_json::to_string(message).expect("relay messages serialize");
            if out.try_send(Outgoing::Text(text)).is_err() {
                // Too slow, or gone: dropped as a relay that left.
                self.lost_relay();
            }
        }
    }

    /// The relay left: nothing fails and no timer runs out, the calls wait for the next relay.
    fn lost_relay(&mut self) {
        self.relay = None;
        self.signed_out = false;
        self.tell(if self.calls.is_empty() {
            RelayState::Idle
        } else {
            RelayState::Waiting
        });
    }
}

/// The bounds the TS wire's schema sets that serde does not: a call id `c` and 1 to 9 digits, a
/// payload of at most 4,000,000 characters, a status up to 599, an error code up to 200.
fn well_formed(message: &DeviceMessage) -> bool {
    let call_id = |id: &str| {
        id.strip_prefix('c')
            .is_some_and(|n| (1..=9).contains(&n.len()) && n.bytes().all(|b| b.is_ascii_digit()))
    };
    match message {
        DeviceMessage::Hello { hash, .. } => {
            hash.len() == 64 && hash.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
        }
        DeviceMessage::SignedOut {} => true,
        DeviceMessage::Event { id, data } => {
            call_id(id) && data.encode_utf16().count() <= 4_000_000
        }
        DeviceMessage::Done { id, status, code } => {
            call_id(id)
                && *status <= 599
                && code
                    .as_ref()
                    .is_none_or(|c| c.encode_utf16().count() <= 200)
        }
    }
}

fn good(version: u32, hash: &str) -> bool {
    let wire = wires::relay();
    version == wire.version && hash == wire.hash
}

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
            let _ = done.send(sent.done.await.unwrap_or_else(|_| CallEnd::of(0, None)));
        });
        call
    }

    fn held(&self) -> Option<watch::Receiver<bool>> {
        Some(self.held.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn hello() -> String {
        let wire = wires::relay();
        json!({"type": "hello", "wire": wire.version, "hash": wire.hash}).to_string()
    }

    fn body() -> Map<String, Value> {
        json!({"model": "m", "input": []})
            .as_object()
            .unwrap()
            .clone()
    }

    async fn next(out: &mut mpsc::Receiver<Outgoing>) -> Outgoing {
        tokio::time::timeout(Duration::from_secs(2), out.recv())
            .await
            .unwrap()
            .unwrap()
    }

    fn text(message: &TableMessage) -> Outgoing {
        Outgoing::Text(serde_json::to_string(message).unwrap())
    }

    #[tokio::test]
    async fn a_call_waits_for_a_phone_then_streams_and_ends() {
        let hub = RelayHandle::spawn(CancellationToken::new());
        let mut call = hub.call(body()).await.unwrap();
        assert_eq!(*hub.state().borrow(), RelayState::Waiting);
        let (out, mut device) = mpsc::channel(OUTBOX);
        hub.connect(1, out).await;
        hub.frame(1, hello()).await;
        assert_eq!(next(&mut device).await, text(&TableMessage::Welcome {}));
        assert_eq!(
            next(&mut device).await,
            text(&TableMessage::Call {
                id: "c1".into(),
                body: body()
            })
        );
        hub.frame(
            1,
            json!({"type": "event", "id": "c1", "data": "{}"}).to_string(),
        )
        .await;
        hub.frame(
            1,
            json!({"type": "done", "id": "c1", "status": 200}).to_string(),
        )
        .await;
        assert_eq!(call.items.recv().await, Some(CallItem::Data("{}".into())));
        assert_eq!(call.done.await.unwrap(), CallEnd::of(200, None));
    }

    #[tokio::test]
    async fn a_dropped_phone_gets_the_call_again_and_the_reader_restarts() {
        let hub = RelayHandle::spawn(CancellationToken::new());
        let (out, mut first) = mpsc::channel(OUTBOX);
        hub.connect(1, out).await;
        hub.frame(1, hello()).await;
        let mut call = hub.call(body()).await.unwrap();
        next(&mut first).await;
        next(&mut first).await;
        hub.gone(1).await;
        let (out, mut second) = mpsc::channel(OUTBOX);
        hub.connect(2, out).await;
        hub.frame(2, hello()).await;
        assert_eq!(next(&mut second).await, text(&TableMessage::Welcome {}));
        assert_eq!(
            next(&mut second).await,
            text(&TableMessage::Call {
                id: "c1".into(),
                body: body()
            })
        );
        assert_eq!(call.items.recv().await, Some(CallItem::Restart));
        hub.cancel(&call.id).await;
        assert_eq!(
            next(&mut second).await,
            text(&TableMessage::Cancel { id: "c1".into() })
        );
        assert_eq!(call.done.await.unwrap().status, 0);
    }

    #[tokio::test]
    async fn a_wrong_hello_is_refused() {
        let hub = RelayHandle::spawn(CancellationToken::new());
        let (out, mut device) = mpsc::channel(OUTBOX);
        hub.connect(1, out).await;
        hub.frame(
            1,
            json!({"type": "hello", "wire": 1, "hash": "0".repeat(64)}).to_string(),
        )
        .await;
        assert_eq!(
            next(&mut device).await,
            Outgoing::Close(CLOSE_RELAY_REFUSED, "wrong hello")
        );
    }
}
