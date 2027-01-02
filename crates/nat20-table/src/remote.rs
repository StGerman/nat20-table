//! The table over iroh (CON-101; design `docs/design/iroh-transport-design.md` §3, decision 0142):
//! a QUIC endpoint beside the TCP listener, which a phone on any network dials by its key.
//!
//! Each stream a phone opens is one HTTP/1.1 connection, handed to the same routes, tokens and
//! `ArtGate` the home network's connections go to: a seat's WebSocket holds its stream, a picture
//! takes one for a moment. So a message is the same whichever way it came. What goes over iroh is
//! the seat and the art; the relay wire and `/admin` are not on this side (decision 0142: iroh never
//! carries a model request, a model answer or a ChatGPT token).

use std::{
    fmt, io,
    net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr},
    path::Path,
    sync::Arc,
    time::{Duration, Instant},
};

use axum::serve::Listener;
use futures_util::StreamExt;
use iroh::{
    Endpoint, EndpointId, RelayConfig, RelayMap, RelayMode, RelayUrl, SecretKey, TransportAddr,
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

pub use nat20_runtime::ALPN;
use nat20_runtime::{TableAddress, TableLine, Ways};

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

impl fmt::Debug for RemoteConfig {
    /// Neither secret is ever printed.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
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

    /// A game's Machine in the cloud (CON-104): a key of its own, gone with it, and our relay with
    /// its `pass`.
    pub fn new_key(pass: String) -> Self {
        Self {
            key: SecretKey::generate(),
            relay: RELAY.parse().expect("our relay's address"),
            pass,
        }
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
        for number in 1.. {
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
                    tokio::join!(streams_of(&connection, &to), log_ways(&connection, number));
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

/// How a table answered a check from outside.
#[derive(Debug, Clone, Copy)]
pub struct Reached {
    /// From the dial to a line that is up.
    pub connected: Duration,
    /// From a request on that line to its answer.
    pub answered: Duration,
}

/// Dials the table of `link` as a phone on another network does, through the relay and never
/// straight, and asks it for a picture nobody was shown. It takes no seat and reads nothing of the
/// game. The error says what a player should be told.
pub async fn reach(link: &str) -> Result<Reached, String> {
    let query = link.split_once('?').map_or("", |(_, query)| query);
    let named = |name: &str| -> Option<String> {
        let mut pairs = form_urlencoded::parse(query.as_bytes());
        pairs.find(|(n, _)| n == name).map(|(_, v)| v.into_owned())
    };
    let (Some(peer), Some(via), Some(pass)) = (named("peer"), named("via"), named("pass")) else {
        return Err("it is open on this network only.".to_owned());
    };
    let (host, table, token) = (named("host"), named("table"), named("token"));
    let port = named("port").and_then(|port| port.parse::<u16>().ok());
    let (Some(host), Some(table), Some(token), Some(port)) = (host, table, token, port) else {
        return Err("its link is not whole.".to_owned());
    };
    let to = TableAddress::new(&peer, &via, &pass, &host, port)
        .map_err(|_| "its link names no table server.".to_owned())?;
    let start = Instant::now();
    let line = TableLine::dial(&to, Ways::RelayOnly)
        .await
        .map_err(|why| format!("it does not answer through the relay ({why})."))?;
    let connected = start.elapsed();
    let start = Instant::now();
    let answer = line
        .get(&format!("/table/{table}/art/none.jpg"), &token, None)
        .await;
    let answered = start.elapsed();
    line.close().await;
    match answer {
        Ok(answer) if answer.status == 404 => Ok(Reached {
            connected,
            answered,
        }),
        Ok(answer) => Err(format!("it answers {} from outside.", answer.status)),
        Err(_) => Err("it was reached through the relay but did not answer.".to_owned()),
    }
}

/// How a phone's messages travel, for the log: never its address, which says where the player is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Way {
    /// Straight, from an address of a private network: the phone is at home.
    Home,
    /// Straight, from any other address. Over IPv6 that can be a phone at home too.
    Straight,
    /// Through the relay.
    Relayed,
}

impl Way {
    fn of(address: &TransportAddr) -> Self {
        let TransportAddr::Ip(address) = address else {
            return Self::Relayed;
        };
        let private = match address.ip().to_canonical() {
            IpAddr::V4(ip) => ip.is_private() || ip.is_link_local() || ip.is_loopback(),
            IpAddr::V6(ip) => {
                ip.is_unique_local() || ip.is_unicast_link_local() || ip.is_loopback()
            }
        };
        if private { Self::Home } else { Self::Straight }
    }
}

impl fmt::Display for Way {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Home => "straight, from this network",
            Self::Straight => "straight, from another network or over IPv6",
            Self::Relayed => "through the relay",
        })
    }
}

/// Says on stderr which way the phone's connection goes each time that changes, and when it ends,
/// so a game played away from home can be told from one played on the sofa.
async fn log_ways(connection: &Connection, number: u64) {
    let start = Instant::now();
    let say = |what: String| {
        let now = jiff::Timestamp::now();
        eprintln!("nat20: {now:.0} phone connection {number}: {what}");
    };
    let mut last = None;
    let mut changes = connection.paths_stream();
    while let Some(paths) = changes.next().await {
        let Some(path) = paths.iter().find(|path| path.is_selected()) else {
            continue;
        };
        let way = Way::of(path.remote_addr());
        if last.replace(way) != Some(way) {
            say(format!(
                "{way}, {} ms there and back",
                path.rtt().as_millis()
            ));
        }
    }
    say(format!("ended after {} s", start.elapsed().as_secs()));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_log_tells_a_phone_at_home_from_one_elsewhere() {
        let from = |ip: &str| Way::of(&TransportAddr::Ip(SocketAddr::new(ip.parse().unwrap(), 9)));
        for home in [
            "192.168.1.7",
            "::ffff:10.0.0.7",
            "172.20.10.2",
            "fe80::1",
            "fd00::1",
        ] {
            assert_eq!(from(home), Way::Home, "{home}");
        }
        for elsewhere in ["203.0.113.9", "2001:db8::9"] {
            assert_eq!(from(elsewhere), Way::Straight, "{elsewhere}");
        }
        let relay = TransportAddr::Relay(RELAY.parse().unwrap());
        assert_eq!(Way::of(&relay), Way::Relayed);
    }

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
