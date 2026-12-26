//! What an actor writes to a socket it does not hold: the seat's, the relay's and the agents'.

use tokio::sync::mpsc;

/// How many messages may wait for one socket. A window that reads slower than that is dropped (its
/// log stays for its resume), so a stalled reader cannot grow the server's memory.
pub const OUTBOX: usize = 1024;

/// Where an actor writes to one socket.
pub type Outbox = mpsc::Sender<Outgoing>;

/// What a connection writes to its socket.
#[derive(Debug, Clone, PartialEq)]
pub enum Outgoing {
    /// One message, as JSON text.
    Text(String),
    /// Several messages in order, taking one place in the outbox: a resume, however long the
    /// game's log.
    Batch(Vec<String>),
    /// Close the socket with this code and reason.
    Close(u16, &'static str),
}
