//! The table over iroh (CON-101; design `docs/design/iroh-transport-design.md` §3, decision 0142):
//! a QUIC endpoint beside the TCP listener, which a phone on any network dials by its key.
//!
//! Each stream a phone opens is one HTTP/1.1 connection, handed to the same routes, tokens and
//! `ArtGate` the home network's connections go to: a seat's WebSocket holds its stream, a picture
//! takes one for a moment. So a message is the same whichever way it came. What goes over iroh is
//! the seat and the art; the relay wire and `/admin` are not on this side (decision 0142: iroh never
//! carries a model request, a model answer or a ChatGPT token).

use std::{
    io,
    net::{Ipv4Addr, Ipv6Addr, SocketAddr},
    path::Path,
    sync::Arc,
    time::Duration,
};

use axum::serve::Listener;
use iroh::{
    Endpoint, EndpointId, RelayConfig, RelayMap, RelayMode, RelayUrl, SecretKey,
    endpoint::{
        BindOpts, Connection, Incoming, QuicTransportConfig, RecvStream, SendStream, presets,
    },
};
use tokio::{
    io::Join,
    sync::{Semaphore, mpsc},
};
use tokio_util::sync::CancellationToken;

use crate::home;

/// What the two sides say they speak.
pub const ALPN: &[u8] = b"fineprint/1";

/// Our relay on Fly (CON-103, `deploy/fly/relay/`).
pub const RELAY: &str = "https://nat20-relay.fly.dev/";

/// Phones connected at once, and streams one of them may hold open: a seat, an agent wire and a
/// screenful of pictures. A connection past the first is refused, a stream past the second waits.
const CONNECTIONS: usize = 16;
const STREAMS: u32 = 32;

/// How long a phone may take over the handshake.
const HANDSHAKE: Duration = Duration::from_secs(10);

/// How the endpoint is started.
#[derive(Clone)]
pub struct RemoteConfig {
    /// The table server's key: its public half is the `peer` of every link, so a phone that dials
    /// it reaches this server and no other.
    pub key: SecretKey,
    /// The relay both sides meet at, a link's `via`.
    pub relay: RelayUrl,
    /// What the relay asks its clients for, a link's `pass`. It keeps strangers' traffic off our
    /// relay and opens no table.
    pub pass: String,
}

impl std::fmt::Debug for RemoteConfig {
    /// Neither secret is ever printed.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RemoteConfig")
            .field("peer", &self.key.public())
            .field("relay", &self.relay)
            .finish_non_exhaustive()
    }
}

impl RemoteConfig {
    /// This machine's: the key kept in `~/.nat20/table.key`, made the first time, and our relay
    /// with the pass in `~/.nat20/relay-token`.
    pub fn of_this_machine() -> Result<Self, String> {
        let dir = home::dir().map_err(|e| e.to_string())?;
        let file = dir.join("relay-token");
        let pass = std::fs::read_to_string(&file)
            .map_err(|e| format!("cannot read the relay's token {}: {e}", file.display()))?;
        Ok(Self {
            key: kept_key(&dir.join("table.key"))?,
            relay: RELAY.parse().expect("our relay's address"),
            pass: pass.trim().to_owned(),
        })
    }

    /// What a table's link says about reaching this server from anywhere.
    pub fn dial(&self) -> Dial {
        Dial {
            peer: self.key.public(),
            via: self.relay.clone(),
            pass: self.pass.clone(),
        }
    }
}

/// The part of a table's link that works off the home network.
#[derive(Debug, Clone)]
pub struct Dial {
    /// The server's endpoint id.
    pub peer: EndpointId,
    /// The relay it is reached through.
    pub via: RelayUrl,
    /// What that relay asks for.
    pub pass: String,
}

/// The key in `file`, or a new one written there for this user only. A file that is not a key is
/// an error, never replaced: a new key would make every phone's last table unreachable.
fn kept_key(file: &Path) -> Result<SecretKey, String> {
    match std::fs::read(file) {
        Ok(bytes) => <[u8; 32]>::try_from(bytes)
            .map(|bytes| SecretKey::from_bytes(&bytes))
            .map_err(|_| format!("{} is not a table's key", file.display())),
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            let key = SecretKey::generate();
            home::write_private(file, &key.to_bytes())
                .map_err(|e| format!("cannot write {}: {e}", file.display()))?;
            Ok(key)
        }
        Err(e) => Err(format!("cannot read {}: {e}", file.display())),
    }
}

/// Binds the endpoint. It listens on `at`'s address and port over UDP, the TCP listener's own, so
/// a phone on the home network can dial it there with no relay. Nothing is published to anyone's
/// address lookup: the link says where to dial.
pub async fn bind(config: &RemoteConfig, at: SocketAddr) -> io::Result<Endpoint> {
    let relay = RelayConfig::from(config.relay.clone()).with_auth_token(config.pass.clone());
    let transport = QuicTransportConfig::builder()
        .max_concurrent_bidi_streams(STREAMS.into())
        .max_concurrent_uni_streams(0u32.into())
        .build();
    let mut builder = Endpoint::builder(presets::Minimal)
        .secret_key(config.key.clone())
        .alpns(vec![ALPN.to_vec()])
        .relay_mode(RelayMode::Custom(RelayMap::from(relay)))
        .transport_config(transport)
        .clear_ip_transports()
        .bind_addr(at)
        .map_err(io::Error::other)?;
    if at.ip() == Ipv4Addr::UNSPECIFIED {
        // A phone on cellular often has IPv6 with no router in between.
        let any = SocketAddr::from((Ipv6Addr::UNSPECIFIED, 0));
        builder = builder
            .bind_addr_with_opts(any, BindOpts::default().set_is_required(false))
            .map_err(io::Error::other)?;
    }
    builder.bind().await.map_err(io::Error::other)
}

/// Says so on stderr when the relay takes no connection from this server within a quarter of a
/// minute: off, unreachable, or refusing its pass. The endpoint keeps trying.
pub async fn warn_without_relay(endpoint: Endpoint) {
    let relay = tokio::time::timeout(Duration::from_secs(15), endpoint.online());
    if relay.await.is_err() && !endpoint.is_closed() {
        eprintln!(
            "nat20: the relay does not answer, so a phone off this network can't reach the tables yet."
        );
    }
}

/// One stream a phone opened, as the connection `axum` serves.
type Stream = Join<RecvStream, SendStream>;

/// The streams of every phone's connection, for `axum::serve`.
pub struct Streams {
    from: mpsc::Receiver<(Stream, EndpointId)>,
    id: EndpointId,
}

impl Listener for Streams {
    type Io = Stream;
    type Addr = EndpointId;

    async fn accept(&mut self) -> (Self::Io, Self::Addr) {
        match self.from.recv().await {
            Some(stream) => stream,
            // The endpoint closed: no more streams, until the server's own stop ends the serving.
            None => std::future::pending().await,
        }
    }

    fn local_addr(&self) -> io::Result<Self::Addr> {
        Ok(self.id)
    }
}

/// Takes the phones' connections and their streams until `stop`, then closes the endpoint.
pub fn listen(endpoint: Endpoint, stop: CancellationToken) -> Streams {
    let (to, from) = mpsc::channel(STREAMS as usize);
    let id = endpoint.id();
    tokio::spawn(async move {
        let room = Arc::new(Semaphore::new(CONNECTIONS));
        loop {
            let incoming = tokio::select! {
                () = stop.cancelled() => break,
                incoming = endpoint.accept() => incoming,
            };
            let Some(incoming) = incoming else { break };
            let Ok(place) = room.clone().try_acquire_owned() else {
                incoming.refuse();
                continue;
            };
            let to = to.clone();
            tokio::spawn(async move {
                if let Some(connection) = shaken(incoming).await {
                    streams_of(&connection, &to).await;
                }
                drop(place);
            });
        }
        // Gives the seats' closing frames a moment to leave, then ends every connection.
        let _ = tokio::time::timeout(Duration::from_secs(3), endpoint.close()).await;
    });
    Streams { from, id }
}

/// The connection once its handshake is done; `None` for one that fails it or takes too long.
async fn shaken(incoming: Incoming) -> Option<Connection> {
    let accepting = incoming.accept().ok()?;
    tokio::time::timeout(HANDSHAKE, accepting).await.ok()?.ok()
}

/// Hands on every stream the phone opens, until its connection ends or the server stops.
async fn streams_of(connection: &Connection, to: &mpsc::Sender<(Stream, EndpointId)>) {
    let who = connection.remote_id();
    while let Ok((send, recv)) = connection.accept_bi().await {
        if to.send((tokio::io::join(recv, send), who)).await.is_err() {
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_key_is_kept_and_a_broken_one_is_never_replaced() {
        let dir = std::env::temp_dir().join(format!("nat20-key-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let file = dir.join("table.key");
        let first = kept_key(&file).unwrap();
        assert_eq!(kept_key(&file).unwrap().public(), first.public());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&file).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o600);
        }
        std::fs::write(&file, b"short").unwrap();
        assert!(kept_key(&file).is_err());
        assert_eq!(std::fs::read(&file).unwrap(), b"short");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn neither_secret_is_printed() {
        let config = RemoteConfig {
            key: SecretKey::from_bytes(&[7; 32]),
            relay: RELAY.parse().unwrap(),
            pass: "the-relay-pass".into(),
        };
        let said = format!("{config:?}");
        assert!(!said.contains("the-relay-pass"), "{said}");
        assert!(!said.contains("[7, 7"), "{said}");
    }
}
