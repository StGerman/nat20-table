//! A phone's way to its table from any network (CON-102; design `docs/design/iroh-transport-design.md`
//! §3, decision 0142): the iroh endpoint that dials the table server by its key, the seat's and the
//! agents' frames over it, and the pictures.
//!
//! Each stream is one HTTP/1.1 connection to the routes the server answers at home, so what is said
//! on it is the same. It carries what a table and a player say to each other: never a model request,
//! a model answer or a ChatGPT token, which go from the phone to OpenAI by themselves.
//!
//! A line lives while the app is in front. The app closes it on the way to the background and dials
//! a new one on return, where each wire resumes as after any drop.

use std::{net::SocketAddr, time::Duration};

use bytes::Bytes;
use futures_util::{SinkExt, StreamExt};
use http_body_util::{BodyExt, Empty};
use hyper::{Request, StatusCode, header};
use hyper_util::rt::TokioIo;
use iroh::{
    Endpoint, EndpointAddr, EndpointId, RelayConfig, RelayMap, RelayMode, RelayUrl, Watcher,
    endpoint::{BindError, Connection, RecvStream, SendStream, presets},
};
use tokio::{
    io::Join,
    net::TcpStream,
    sync::mpsc,
    time::{Instant, timeout, timeout_at},
};
use tokio_tungstenite::{
    WebSocketStream,
    tungstenite::{self, Message, protocol::WebSocketConfig},
};

use crate::names;

/// What a phone and a table server say they speak.
pub const ALPN: &[u8] = b"fineprint/1";

/// How long a table may take to answer a dial, or a wire's first request.
const DIAL: Duration = Duration::from_secs(10);
/// How long a picture may bring nothing, and how long one frame may wait to leave.
const STALL: Duration = Duration::from_secs(15);
/// How long the relay's name, and each of its addresses, may take when a failed dial looks for why.
const KNOCK: Duration = Duration::from_secs(2);
/// How long a goodbye may take.
const CLOSE: Duration = Duration::from_secs(2);
/// The largest frame and the largest picture taken: the plates are up to 8 MB on disk.
const MAX_FRAME: usize = 16 << 20;
const MAX_PICTURE: usize = 32 << 20;
/// Frames held for a side that is slower than the other. Past it the slower one is waited for.
const HELD: usize = 64;

/// Where a table server is, from the table's link (`contract/protocol.md`, "From any network").
#[derive(Clone)]
pub struct TableAddress {
    peer: EndpointId,
    via: RelayUrl,
    pass: String,
    near: Option<SocketAddr>,
}

impl std::fmt::Debug for TableAddress {
    /// The relay's pass is never printed.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TableAddress")
            .field("peer", &self.peer)
            .field("via", &self.via)
            .field("near", &self.near)
            .finish_non_exhaustive()
    }
}

/// A link whose `peer` is not a key or whose `via` is not a relay's address.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NotAnAddress;

impl TableAddress {
    /// Reads a link's `peer`, `via` and `pass`, and its `host` and `port`, which are tried too when
    /// the host is an address: at home the phone then needs no relay.
    pub fn new(
        peer: &str,
        via: &str,
        pass: &str,
        host: &str,
        port: u16,
    ) -> Result<Self, NotAnAddress> {
        Ok(Self {
            peer: peer.parse().map_err(|_| NotAnAddress)?,
            via: via.parse().map_err(|_| NotAnAddress)?,
            pass: pass.to_owned(),
            near: host.parse().ok().map(|ip| SocketAddr::new(ip, port)),
        })
    }
}

/// Which ways a line may go.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ways {
    /// Through the relay first, then straight to the server when a path is found.
    Any,
    /// Through the relay only, as every table on Fly is reached (design §3.5): to measure it, and
    /// for tests.
    RelayOnly,
}

/// Why something on a line did not work.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LineError {
    /// The table did not answer in time, or the line is gone. Dial again.
    Lost,
    /// The server answered with this status instead of opening the wire: 401 for a wrong token or
    /// a table that is gone.
    Refused(u16),
}

/// Why a dial brought no line, for whoever looks for the fault: what the relay said, if anything.
/// It never holds the relay's pass.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoLine(String);

impl std::fmt::Display for NoLine {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// What a picture's request was answered with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answer {
    /// 200 with the file, 304 when `etag` still holds, 404 for one the seat was not shown.
    pub status: u16,
    pub etag: Option<String>,
    pub body: Vec<u8>,
}

/// What comes in on a wire.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Heard {
    Text(String),
    /// The wire's end, once and last: the server's close code, or `None` when the line dropped.
    Closed(Option<u16>),
}

/// One wire, open: the seat's, or the agents'. Dropping `say` closes it, and what was already said
/// still leaves.
#[derive(Debug)]
pub struct TableWindow {
    pub say: mpsc::Sender<String>,
    pub hear: mpsc::Receiver<Heard>,
}

/// One stream of the connection.
type Stream = Join<RecvStream, SendStream>;

/// This phone's end of a line to `to`. Its key is a new one each time.
async fn bind(to: &TableAddress, ways: Ways) -> Result<Endpoint, BindError> {
    let relay = RelayConfig::from(to.via.clone()).with_auth_token(to.pass.clone());
    let mut builder = Endpoint::builder(presets::Minimal)
        .relay_mode(RelayMode::Custom(RelayMap::from(relay)))
        .dns_resolver(names::of_the_device());
    if ways == Ways::RelayOnly {
        builder = builder.clear_ip_transports();
    }
    builder.bind().await
}

/// How the endpoint stands with its relay, `via`.
async fn relay_now(endpoint: &Endpoint, via: &RelayUrl) -> String {
    let relays = endpoint.home_relay_status().get();
    let Some(relay) = relays.first() else {
        // The endpoint keeps to itself why it found none.
        return format!("not found, {}", knock(endpoint, via).await);
    };
    match relay.last_error() {
        _ if relay.is_connected() => "connected".to_owned(),
        Some(e) => format!("{e:#}"),
        None => "no answer yet".to_owned(),
    }
}

/// Whether the relay's name has an address here, and whether the address answers.
async fn knock(endpoint: &Endpoint, via: &RelayUrl) -> String {
    let (Some(host), Some(port)) = (via.host_str(), via.port_or_known_default()) else {
        return "its address names no host".to_owned();
    };
    let Ok(dns) = endpoint.dns_resolver() else {
        return "no name lookup".to_owned();
    };
    let found: Vec<_> = match dns.lookup_ipv4_ipv6(host, KNOCK).await {
        Ok(found) => found.collect(),
        Err(e) => return format!("its name has no address here: {e:#}"),
    };
    let mut said = Vec::new();
    for ip in found {
        said.push(match timeout(KNOCK, TcpStream::connect((ip, port))).await {
            Ok(Ok(_)) => format!("{ip} answers"),
            Ok(Err(e)) => format!("{ip}: {e}"),
            Err(_) => format!("{ip} is silent"),
        });
    }
    said.join(", ")
}

/// A phone's connection to a table server.
#[derive(Debug)]
pub struct TableLine {
    endpoint: Endpoint,
    connection: Connection,
}

impl TableLine {
    /// Dials the server that holds the address's key. The phone's own key is a new one each time:
    /// the seat token says who may sit.
    pub async fn dial(to: &TableAddress, ways: Ways) -> Result<Self, NoLine> {
        let mut server = EndpointAddr::new(to.peer).with_relay_url(to.via.clone());
        if let (Ways::Any, Some(near)) = (ways, to.near) {
            server = server.with_ip_addr(near);
        }
        let endpoint = match bind(to, ways).await {
            Ok(endpoint) => endpoint,
            Err(e) => return Err(NoLine(format!("no endpoint on this device: {e:#}"))),
        };
        let table = match timeout(DIAL, endpoint.connect(server, ALPN)).await {
            Ok(Ok(connection)) => {
                return Ok(Self {
                    endpoint,
                    connection,
                });
            }
            Ok(Err(e)) => format!("{e:#}"),
            Err(_) => format!("no answer in {} s", DIAL.as_secs()),
        };
        let relay = relay_now(&endpoint, &to.via).await;
        let _ = timeout(CLOSE, endpoint.close()).await;
        Err(NoLine(format!("the table: {table}; the relay: {relay}")))
    }

    async fn stream(&self) -> Result<Stream, LineError> {
        let (send, recv) = self
            .connection
            .open_bi()
            .await
            .map_err(|_| LineError::Lost)?;
        Ok(tokio::io::join(recv, send))
    }

    /// Opens the wire at `path`, its query with the token included.
    pub async fn window(&self, path: &str) -> Result<TableWindow, LineError> {
        let config = WebSocketConfig::default()
            .max_message_size(Some(MAX_FRAME))
            .max_frame_size(Some(MAX_FRAME));
        let opening = async {
            let stream = self.stream().await?;
            let url = format!("ws://table{path}");
            tokio_tungstenite::client_async_with_config(url, stream, Some(config))
                .await
                .map_err(|e| match e {
                    tungstenite::Error::Http(answer) => {
                        LineError::Refused(answer.status().as_u16())
                    }
                    // A path that is no address, which dialling again would not mend.
                    tungstenite::Error::Url(_) | tungstenite::Error::HttpFormat(_) => {
                        LineError::Refused(StatusCode::BAD_REQUEST.as_u16())
                    }
                    _ => LineError::Lost,
                })
        };
        let (socket, _) = timeout(DIAL, opening)
            .await
            .map_err(|_| LineError::Lost)??;
        let (say, said) = mpsc::channel(HELD);
        let (heard, hear) = mpsc::channel(HELD);
        tokio::spawn(carry(socket, said, heard));
        Ok(TableWindow { say, hear })
    }

    /// Asks for the file at `path` with the seat token, which never rides in the address. `etag` is
    /// the one an older copy came with.
    pub async fn get(
        &self,
        path: &str,
        token: &str,
        etag: Option<&str>,
    ) -> Result<Answer, LineError> {
        let mut request = Request::get(path)
            .header(header::HOST, "table")
            .header(header::AUTHORIZATION, format!("Bearer {token}"));
        if let Some(etag) = etag {
            request = request.header(header::IF_NONE_MATCH, etag);
        }
        // A path or a token that is no HTTP is one no table named: the answer a table would give.
        let Ok(request) = request.body(Empty::<Bytes>::new()) else {
            return Err(LineError::Refused(StatusCode::BAD_REQUEST.as_u16()));
        };
        let stream = timeout(DIAL, self.stream())
            .await
            .map_err(|_| LineError::Lost)??;
        let (mut sender, connection) = hyper::client::conn::http1::handshake(TokioIo::new(stream))
            .await
            .map_err(|_| LineError::Lost)?;
        let answer = async {
            let response = timeout(STALL, sender.send_request(request))
                .await
                .ok()?
                .ok()?;
            read(response).await
        };
        tokio::pin!(answer);
        // Driven here rather than on a task, so a request that is dropped ends its stream at once.
        let answer = tokio::select! {
            answer = &mut answer => answer,
            // The stream may end with its last bytes still to be read.
            _ = connection => answer.await,
        };
        answer.ok_or(LineError::Lost)
    }

    /// Waits until the line is gone, whichever side let it go.
    pub async fn closed(&self) {
        self.connection.closed().await;
    }

    /// Says goodbye, so the server frees the seat at once, and lets the network go.
    pub async fn close(&self) {
        self.connection.close(0u32.into(), b"closed");
        let _ = timeout(CLOSE, self.endpoint.close()).await;
    }
}

/// The whole answer, or `None` when it stalls, breaks off or is larger than any picture.
async fn read(response: hyper::Response<hyper::body::Incoming>) -> Option<Answer> {
    let status = response.status().as_u16();
    let etag = response
        .headers()
        .get(header::ETAG)
        .and_then(|tag| tag.to_str().ok())
        .map(str::to_owned);
    let mut incoming = response.into_body();
    let mut body = Vec::new();
    while let Some(frame) = timeout(STALL, incoming.frame()).await.ok()? {
        if let Ok(data) = frame.ok()?.into_data() {
            if body.len() + data.len() > MAX_PICTURE {
                return None;
            }
            body.extend_from_slice(&data);
        }
    }
    Some(Answer { status, etag, body })
}

/// Carries one wire's frames until either side ends it, and says how it ended.
async fn carry(
    mut socket: WebSocketStream<Stream>,
    mut said: mpsc::Receiver<String>,
    heard: mpsc::Sender<Heard>,
) {
    let code = loop {
        tokio::select! {
            text = said.recv() => {
                let Some(text) = text else {
                    break closed(&mut socket).await;
                };
                match timeout(STALL, socket.send(Message::Text(text.into()))).await {
                    Ok(Ok(())) => {}
                    // The server may have closed first, and its reason is still to be read.
                    Ok(Err(_)) => break closed(&mut socket).await,
                    Err(_) => break None,
                }
            }
            // Room for a frame before it is read, so a slow app slows the table and no frame is lost.
            next = async {
                let room = heard.reserve().await.ok()?;
                Some((room, socket.next().await))
            } => match next {
                Some((room, Some(Ok(Message::Text(text))))) => room.send(Heard::Text(text.to_string())),
                Some((_, Some(Ok(Message::Close(frame))))) => {
                    let code = frame.map(|f| f.code.into());
                    let _ = timeout(CLOSE, socket.close(None)).await;
                    break code;
                }
                Some((_, Some(Ok(_)))) => {}
                Some((_, Some(Err(_)) | None)) => break None,
                // Nobody listens any more.
                None => {
                    let _ = closed(&mut socket).await;
                    return;
                }
            },
        }
    };
    let _ = heard.send(Heard::Closed(code)).await;
}

/// Closes the socket and gives the server's code, waiting a moment for it.
async fn closed(socket: &mut WebSocketStream<Stream>) -> Option<u16> {
    let by = Instant::now() + CLOSE;
    let _ = timeout_at(by, socket.close(None)).await;
    loop {
        match timeout_at(by, socket.next()).await {
            Ok(Some(Ok(Message::Close(frame)))) => return frame.map(|f| f.code.into()),
            Ok(Some(Ok(_))) => {}
            Ok(Some(Err(_)) | None) | Err(_) => return None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PEER: &str = "ea4a6c63e29c520abef5507b132ec5f9954776aebebe7b92421eea691446d22c";
    const VIA: &str = "https://relay.example/";

    #[test]
    fn a_link_is_an_address_only_with_a_key_and_a_relay() {
        let read = |peer, via, host| TableAddress::new(peer, via, "the-pass", host, 8765);
        let home = read(PEER, VIA, "192.168.1.20").unwrap();
        assert_eq!(home.near, Some("192.168.1.20:8765".parse().unwrap()));
        // A name is looked up on the home network only; the relay finds the server without it.
        assert_eq!(read(PEER, VIA, "mac.local").unwrap().near, None);
        assert_eq!(read("mac", VIA, "mac.local").unwrap_err(), NotAnAddress);
        assert_eq!(
            read(PEER, "nowhere", "mac.local").unwrap_err(),
            NotAnAddress
        );
        assert!(!format!("{home:?}").contains("the-pass"));
    }

    /// On some networks iroh's own lookup never ends (`names.rs`).
    #[tokio::test]
    async fn a_phone_asks_itself_where_the_relay_is() {
        let to = TableAddress::new(PEER, VIA, "the-pass", "mac.local", 8765).unwrap();
        let endpoint = bind(&to, Ways::Any).await.unwrap();
        let names = format!("{:?}", endpoint.dns_resolver().unwrap());
        assert!(names.contains("DeviceNames"), "{names}");
        endpoint.close().await;
    }
}
