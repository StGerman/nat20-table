//! iroh remote-play spike (decision 0142, design §7): the table side (`serve`) and the phone side
//! (`connect`, `ping`, `fetch`), with a small blocking C API for the iPhone harness.
//!
//! Protocol on ALPN `fineprint/spike/0`, one bidirectional stream per job, first byte its kind:
//! - `P` ping: repeated `u32` length + payload, echoed back (a stand-in for ToolCall/ToolResult);
//! - `A` art: the client sends `u32` length + a file name, the server answers `u64` length + bytes
//!   (0 = not found), standing in for `GET /table/{id}/art/…` behind `ArtGate`.

use std::{
    ffi::{CStr, CString, c_char},
    path::PathBuf,
    sync::{Arc, Mutex, OnceLock},
    time::{Duration, Instant},
};

use anyhow::{Context, Result, anyhow};
use iroh::{
    Endpoint, EndpointAddr, EndpointId, RelayConfig, RelayMap, RelayMode, RelayUrl, SecretKey,
    endpoint::{Builder, Connection, presets},
};
use serde_json::{Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

pub const ALPN: &[u8] = b"fineprint/spike/0";
const PING_BYTES: usize = 1024;

/// What a path looks like now: `direct`, `relay`, or `none`, and its round trip in ms.
pub fn path_now(conn: &Connection) -> (String, Option<f64>) {
    let paths = conn.paths();
    for path in paths.iter() {
        if path.is_selected() {
            let kind = if path.is_relay() { "relay" } else { "direct" };
            return (kind.to_owned(), Some(path.rtt().as_secs_f64() * 1000.0));
        }
    }
    ("none".to_owned(), None)
}

/// Our relay on Fly (CON-103, `deploy/fly/relay/`) in place of n0's: `IROH_SPIKE_RELAY=<url>` and
/// `IROH_SPIKE_RELAY_TOKEN=<token>`, read at run time or, for the iPhone harness, baked in when
/// `build-ios.sh` builds the library. Unset, the spike uses n0's public relays as before.
fn setting(name: &str, built: Option<&'static str>) -> Option<String> {
    std::env::var(name)
        .ok()
        .or(built.map(String::from))
        .filter(|v| !v.is_empty())
}

fn our_relay_url() -> Result<Option<RelayUrl>> {
    setting("IROH_SPIKE_RELAY", option_env!("IROH_SPIKE_RELAY"))
        .map(|url| url.parse().context("IROH_SPIKE_RELAY"))
        .transpose()
}

/// n0's presets (address lookup through their DNS), with our relay alone when one is set.
fn builder() -> Result<Builder> {
    let mut builder = Endpoint::builder(presets::N0).proxy_from_env();
    if let Some(url) = our_relay_url()? {
        let mut relay = RelayConfig::from(url);
        if let Some(token) = setting(
            "IROH_SPIKE_RELAY_TOKEN",
            option_env!("IROH_SPIKE_RELAY_TOKEN"),
        ) {
            relay = relay.with_auth_token(token);
        }
        builder = builder.relay_mode(RelayMode::Custom(RelayMap::from(relay)));
    }
    Ok(builder)
}

/// Which relay this side uses, for the reports.
pub fn relay_name() -> String {
    setting("IROH_SPIKE_RELAY", option_env!("IROH_SPIKE_RELAY")).unwrap_or_else(|| "n0".to_owned())
}

// ---------------------------------------------------------------- table side

/// The table's key, kept in a file so its id survives a restart (design §3.3).
pub fn load_or_make_key(file: &PathBuf) -> Result<SecretKey> {
    if let Ok(bytes) = std::fs::read(file) {
        let bytes: [u8; 32] = bytes.try_into().map_err(|_| anyhow!("bad key file"))?;
        return Ok(SecretKey::from_bytes(&bytes));
    }
    let key = SecretKey::generate();
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(file, key.to_bytes())?;
    Ok(key)
}

pub async fn serve(key: SecretKey, art: PathBuf) -> Result<()> {
    let endpoint = builder()?
        .secret_key(key)
        .alpns(vec![ALPN.to_vec()])
        .bind()
        .await?;
    endpoint.online().await;
    println!("endpoint id: {}", endpoint.id());
    println!("relay: {}", relay_name());
    println!("addr: {:?}", endpoint.addr());
    println!("Copy that id into the phone's spike app.");
    while let Some(incoming) = endpoint.accept().await {
        let art = art.clone();
        tokio::spawn(async move {
            let started = Instant::now();
            let Ok(conn) = (match incoming.accept() {
                Ok(accepting) => accepting.await.map_err(anyhow::Error::from),
                Err(error) => Err(error.into()),
            }) else {
                return;
            };
            let who = conn.remote_id();
            println!("[{who}] connected, path {:?}", path_now(&conn));
            let watch = conn.clone();
            tokio::spawn(async move {
                let mut last = String::new();
                loop {
                    if watch.close_reason().is_some() {
                        println!(
                            "[{who}] closed after {:.1}s",
                            started.elapsed().as_secs_f64()
                        );
                        return;
                    }
                    let (kind, rtt) = path_now(&watch);
                    if kind != last {
                        println!(
                            "[{who}] t+{:.2}s path {kind} rtt {rtt:?}",
                            started.elapsed().as_secs_f64()
                        );
                        last = kind;
                    }
                    tokio::time::sleep(Duration::from_millis(100)).await;
                }
            });
            while let Ok((send, recv)) = conn.accept_bi().await {
                let art = art.clone();
                tokio::spawn(async move {
                    if let Err(error) = serve_stream(send, recv, &art).await {
                        eprintln!("stream: {error:#}");
                    }
                });
            }
        });
    }
    Ok(())
}

async fn serve_stream(
    mut send: iroh::endpoint::SendStream,
    mut recv: iroh::endpoint::RecvStream,
    art: &std::path::Path,
) -> Result<()> {
    let kind = recv.read_u8().await?;
    match kind {
        b'P' => {
            while let Ok(len) = recv.read_u32().await {
                if len as usize > PING_BYTES * 64 {
                    return Err(anyhow!("ping of {len} bytes refused"));
                }
                let mut buf = vec![0; len as usize];
                recv.read_exact(&mut buf).await?;
                send.write_u32(len).await?;
                send.write_all(&buf).await?;
            }
        }
        b'A' => {
            let len = recv.read_u32().await?;
            let mut name = vec![0; len.min(1024) as usize];
            recv.read_exact(&mut name).await?;
            let name = String::from_utf8(name)?;
            // The spike's ArtGate: a bare file name inside the art folder, nothing else.
            let ok = !name.contains('/') && !name.contains("..");
            let bytes = if ok {
                tokio::fs::read(art.join(&name)).await.unwrap_or_default()
            } else {
                vec![]
            };
            send.write_u64(bytes.len() as u64).await?;
            send.write_all(&bytes).await?;
        }
        other => return Err(anyhow!("unknown stream kind {other}")),
    }
    send.finish()?;
    Ok(())
}

// ---------------------------------------------------------------- phone side

pub struct Client {
    endpoint: Endpoint,
    conn: Connection,
}

/// `relay_only` drops the direct transports, so every byte goes through the relay: what a cloud
/// table on Fly sees (design §3.5).
pub async fn bind_client(relay_only: bool) -> Result<Endpoint> {
    let mut builder = builder()?;
    if relay_only {
        builder = builder.clear_ip_transports();
    }
    Ok(builder.bind().await?)
}

/// Dials the table by id (and our relay, when set), and reports how long until
/// connected and until the path went direct (up to `watch` seconds).
pub async fn connect(endpoint: Endpoint, id: &str, watch: f64) -> Result<(Client, Value)> {
    let id: EndpointId = id.trim().parse().context("endpoint id")?;
    let started = Instant::now();
    // With our relay set, the dial names it (the link's `via`, design §3.2), so it does not wait on
    // n0's DNS; without, the id alone, looked up there.
    let mut addr = EndpointAddr::new(id);
    if let Some(url) = our_relay_url()? {
        addr = addr.with_relay_url(url);
    }
    let conn = endpoint.connect(addr, ALPN).await?;
    let connected_ms = started.elapsed().as_secs_f64() * 1000.0;
    let (first, first_rtt) = path_now(&conn);
    let mut direct_ms = if first == "direct" {
        Some(connected_ms)
    } else {
        None
    };
    let deadline = Instant::now() + Duration::from_secs_f64(watch);
    while direct_ms.is_none() && Instant::now() < deadline {
        tokio::time::sleep(Duration::from_millis(100)).await;
        if path_now(&conn).0 == "direct" {
            direct_ms = Some(started.elapsed().as_secs_f64() * 1000.0);
        }
    }
    let (now, rtt) = path_now(&conn);
    let report = json!({
        "connected_ms": connected_ms, "first_path": first, "first_rtt_ms": first_rtt,
        "direct_after_ms": direct_ms, "path": now, "rtt_ms": rtt, "relay": relay_name(),
    });
    Ok((Client { endpoint, conn }, report))
}

impl Client {
    /// `n` round trips of a 1 KB message on one stream (a tool call and its result).
    pub async fn ping(&self, n: usize) -> Result<Value> {
        let (mut send, mut recv) = self.conn.open_bi().await?;
        send.write_u8(b'P').await?;
        let payload = vec![7u8; PING_BYTES];
        let mut times = Vec::with_capacity(n);
        let mut paths = Vec::with_capacity(n);
        for _ in 0..n {
            let t = Instant::now();
            send.write_u32(PING_BYTES as u32).await?;
            send.write_all(&payload).await?;
            let len = recv.read_u32().await?;
            let mut buf = vec![0; len as usize];
            recv.read_exact(&mut buf).await?;
            times.push(t.elapsed().as_secs_f64() * 1000.0);
            paths.push(path_now(&self.conn).0);
        }
        send.finish()?;
        let mut sorted = times.clone();
        sorted.sort_by(f64::total_cmp);
        let pct = |p: f64| sorted[((sorted.len() as f64 - 1.0) * p).round() as usize];
        let relayed = paths.iter().filter(|p| *p == "relay").count();
        Ok(json!({
            "n": n, "p50_ms": pct(0.5), "p95_ms": pct(0.95), "max_ms": pct(1.0),
            "relayed": relayed, "path": path_now(&self.conn).0,
        }))
    }

    pub async fn fetch(&self, name: &str) -> Result<Value> {
        let t = Instant::now();
        let (mut send, mut recv) = self.conn.open_bi().await?;
        send.write_u8(b'A').await?;
        send.write_u32(name.len() as u32).await?;
        send.write_all(name.as_bytes()).await?;
        send.finish()?;
        let len = recv.read_u64().await?;
        let mut buf = vec![0; len as usize];
        recv.read_exact(&mut buf).await?;
        Ok(
            json!({"name": name, "bytes": len, "ms": t.elapsed().as_secs_f64() * 1000.0,
                  "path": path_now(&self.conn).0}),
        )
    }

    pub async fn close(self) {
        self.conn.close(0u32.into(), b"bye");
        self.endpoint.close().await;
    }
}

// ---------------------------------------------------------------- C API for the iPhone

fn runtime() -> &'static tokio::runtime::Runtime {
    static RT: OnceLock<tokio::runtime::Runtime> = OnceLock::new();
    RT.get_or_init(|| {
        tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .expect("tokio runtime")
    })
}

static CLIENT: Mutex<Option<Arc<Client>>> = Mutex::new(None);

fn answer(result: Result<Value>) -> *mut c_char {
    let value = result.unwrap_or_else(|error| json!({"error": format!("{error:#}")}));
    CString::new(value.to_string())
        .expect("json has no NUL")
        .into_raw()
}

/// # Safety
/// `text` is null or a NUL-terminated string that lives for the call.
unsafe fn arg(text: *const c_char) -> String {
    if text.is_null() {
        return String::new();
    }
    // SAFETY: as the caller promised.
    unsafe { CStr::from_ptr(text) }
        .to_string_lossy()
        .into_owned()
}

async fn take_client() {
    let old = CLIENT.lock().expect("lock").take();
    if let Some(old) = old.and_then(|arc| Arc::try_unwrap(arc).ok()) {
        old.close().await;
    }
}

/// Closes any old connection, binds a fresh endpoint and dials `id`. Blocks; returns JSON.
///
/// # Safety
/// `id` is a NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn spike_connect(
    id: *const c_char,
    watch_seconds: f64,
    relay_only: bool,
) -> *mut c_char {
    // SAFETY: as the caller promised.
    let id = unsafe { arg(id) };
    answer(runtime().block_on(async {
        take_client().await;
        let t = Instant::now();
        let endpoint = bind_client(relay_only).await?;
        let bind_ms = t.elapsed().as_secs_f64() * 1000.0;
        let (client, mut report) = connect(endpoint, &id, watch_seconds).await?;
        report["bind_ms"] = json!(bind_ms);
        report["relay_only"] = json!(relay_only);
        *CLIENT.lock().expect("lock") = Some(Arc::new(client));
        Ok(report)
    }))
}

fn with_client<F, Fut>(job: F) -> *mut c_char
where
    F: FnOnce(Arc<Client>) -> Fut,
    Fut: std::future::Future<Output = Result<Value>>,
{
    answer(runtime().block_on(async {
        let client = CLIENT.lock().expect("lock").clone();
        let Some(client) = client else {
            return Err(anyhow!("not connected"));
        };
        job(client).await
    }))
}

#[unsafe(no_mangle)]
pub extern "C" fn spike_ping(n: u32) -> *mut c_char {
    with_client(|c| async move { c.ping(n.max(1) as usize).await })
}

/// # Safety
/// `name` is a NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn spike_fetch(name: *const c_char) -> *mut c_char {
    // SAFETY: as the caller promised.
    let name = unsafe { arg(name) };
    with_client(move |c| async move { c.fetch(&name).await })
}

#[unsafe(no_mangle)]
pub extern "C" fn spike_path() -> *mut c_char {
    with_client(|c| async move {
        let (path, rtt) = path_now(&c.conn);
        Ok(
            json!({"path": path, "rtt_ms": rtt, "closed": c.conn.close_reason().map(|r| r.to_string())}),
        )
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn spike_close() {
    runtime().block_on(take_client());
}

/// # Safety
/// `text` is null or came from one of the calls above, and is freed once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn spike_free(text: *mut c_char) {
    if !text.is_null() {
        // SAFETY: `text` came from `answer`'s `CString::into_raw`.
        drop(unsafe { CString::from_raw(text) });
    }
}
