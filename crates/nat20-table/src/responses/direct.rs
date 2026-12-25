//! `DirectTransport` (TS `direct.ts`; decision 0105, design rust-table-design §7.3): posts from this
//! Mac with a developer's own ChatGPT token, for benches and all-AI runs. A developer tool, never
//! shipped, never the default, never with a phone at the table (the phone is the relay then). The
//! token comes from a file the run names by path; the path, never the token, is all a run records.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use base64::Engine as _;
use reqwest::header::HeaderMap;
use serde_json::{Map, Value};
use tokio::sync::mpsc::UnboundedSender;
use tokio_util::sync::CancellationToken;

use super::transport::{CallEnd, ResponsesCall, Transport, call_pair};
use super::wire::{SESSION_HEADERS, session_of};
use crate::relay::CallItem;

const RESPONSES_URL: &str = "https://api.openai.com/v1/responses";
const TOKEN_URL: &str = "https://auth.openai.com/api/accounts/oauth/token";

/// What a run says when the sign-in in the token file can't be used.
pub const SIGN_IN_FIX: &str =
    "Refresh the ChatGPT sign-in in NAT20_CHATGPT_TOKEN_FILE, then start the run again.";

/// Posts each call over HTTPS with the token in a file. One transport serves every agent of a run,
/// so a 401 several calls get at once spends the rotating refresh token once.
pub struct DirectTransport {
    inner: Arc<Inner>,
}

struct Inner {
    file: PathBuf,
    url: String,
    token_url: String,
    client: reqwest::Client,
    /// Held while a refresh runs.
    refreshing: tokio::sync::Mutex<()>,
    /// How many refreshes ran, and whether the last one worked: a call that waited behind a
    /// refresh takes its outcome, as TS's callers share one refresh promise.
    refreshes: AtomicU64,
    worked: AtomicBool,
    /// The access token the last refresh of this transport wrote.
    issued: Mutex<Option<Issued>>,
}

/// An access token this transport was given by a refresh.
struct Issued {
    token: String,
    /// When to renew it, in ms of this machine's clock; `None` when nothing says how long it lives.
    renew_at: Option<f64>,
}

impl DirectTransport {
    /// A transport over the token file `file` (`NAT20_CHATGPT_TOKEN_FILE`), posting to ChatGPT.
    pub fn new(file: &Path) -> Result<Self, String> {
        Ok(Self::with(
            file,
            crate::http::client()?,
            RESPONSES_URL,
            TOKEN_URL,
        ))
    }

    /// A transport posting calls to `url` and refreshes to `token_url` with `client`; a test points
    /// them at a fake server.
    pub fn with(file: &Path, client: reqwest::Client, url: &str, token_url: &str) -> Self {
        DirectTransport {
            inner: Arc::new(Inner {
                file: file.to_path_buf(),
                url: url.into(),
                token_url: token_url.into(),
                client,
                refreshing: tokio::sync::Mutex::new(()),
                refreshes: AtomicU64::new(0),
                worked: AtomicBool::new(false),
                issued: Mutex::new(None),
            }),
        }
    }
}

impl Transport for DirectTransport {
    fn post(&self, body: &Value, cancel: CancellationToken) -> ResponsesCall {
        let (items, done, call) = call_pair();
        let session = session_of(body).map(str::to_string);
        let (inner, body) = (self.inner.clone(), body.to_string());
        tokio::spawn(async move {
            // A cut call ends as aborted; the session has stopped reading it by then.
            let end = inner
                .run(body, session.as_deref(), &cancel, &items)
                .await
                .unwrap_or_else(|| CallEnd::of(0, Some("aborted")));
            drop(items);
            let _ = done.send(end);
        });
        call
    }

    fn sign_in_fix(&self) -> Option<String> {
        Some(SIGN_IN_FIX.into())
    }
}

impl Inner {
    /// One call to its end; `None` once `cancel` cut it.
    async fn run(
        &self,
        body: String,
        session: Option<&str>,
        cancel: &CancellationToken,
        items: &UnboundedSender<CallItem>,
    ) -> Option<CallEnd> {
        if cancel.is_cancelled() {
            return None;
        }
        // A token past its expiry gets a 400, not a 401, from the API (bench 2026-12-03): refresh it
        // first, and stop as a sign-in when that fails. A token this transport was given is renewed
        // once it has lived its own life, counted from when it came (AGT-194), so a clock running
        // ahead can't spend the refresh token on every call. A token file that can't be read is a
        // sign-in too.
        let Ok(stale) = self.token() else {
            return Some(CallEnd::of(401, None));
        };
        if self.spent(&stale, now_ms()) && !self.refresh(&stale).await {
            return Some(CallEnd::of(401, None));
        }
        let sent = self.token().unwrap_or_default();
        let mut response = self.send(&body, session, &sent, cancel).await?;
        // One refresh and one try again on a 401, as the device does (CON-35).
        if response.as_ref().is_some_and(|r| r.status() == 401) && self.refresh(&sent).await {
            let token = self.token().unwrap_or_default();
            response = self.send(&body, session, &token, cancel).await?;
        }
        let Some(mut response) = response else {
            return Some(CallEnd::of(0, None));
        };
        if response.status() != 200 {
            return Some(end_of(response, now_ms()).await);
        }
        let mut sse = SseData::default();
        loop {
            let chunk = tokio::select! {
                biased;
                () = cancel.cancelled() => return None,
                chunk = response.chunk() => chunk,
            };
            match chunk {
                Ok(Some(bytes)) => {
                    for payload in sse.feed(&bytes) {
                        let _ = items.send(CallItem::Data(payload));
                    }
                }
                Ok(None) => break,
                // The connection dropped mid-stream: no answer, tried again like one that never came.
                Err(error) => {
                    let mut end = CallEnd::of(0, None);
                    end.message = Some(error.to_string());
                    return Some(end);
                }
            }
        }
        if let Some(payload) = sse.finish() {
            let _ = items.send(CallItem::Data(payload));
        }
        Some(CallEnd::of(200, None))
    }

    /// Whether `token` is past its life at `now` (ms): by the time it was given when a refresh of
    /// this transport wrote it, else by its own `exp`.
    fn spent(&self, token: &str, now: f64) -> bool {
        if let Ok(issued) = self.issued.lock()
            && let Some(issued) = issued.as_ref().filter(|i| i.token == token)
        {
            return issued.renew_at.is_some_and(|at| now >= at);
        }
        expired(token, now)
    }

    /// The access token in the file now.
    fn token(&self) -> Result<String, String> {
        read_token_file(&self.file).map(|kept| kept.access_token)
    }

    /// Posts the body with `token`; `Some(None)` when no answer came, `None` once `cancel` cut it.
    async fn send(
        &self,
        body: &str,
        session: Option<&str>,
        token: &str,
        cancel: &CancellationToken,
    ) -> Option<Option<reqwest::Response>> {
        if cancel.is_cancelled() {
            return None;
        }
        let mut request = self
            .client
            .post(&self.url)
            .header("authorization", format!("Bearer {token}"))
            .header("content-type", "application/json")
            .header("accept", "text/event-stream")
            .body(body.to_string());
        if let Some(session) = session {
            for name in SESSION_HEADERS {
                request = request.header(name, session);
            }
        }
        let request = request.send();
        tokio::select! {
            biased;
            () = cancel.cancelled() => None,
            response = request => Some(response.ok()),
        }
    }

    /// Refreshes the file's access token when `rejected` got a 401 or is past its expiry; false
    /// when it cannot. A call that comes while another refreshes waits for it, then finds the new
    /// token in the file and is done.
    async fn refresh(&self, rejected: &str) -> bool {
        let before = self.refreshes.load(Ordering::SeqCst);
        let _running = self.refreshing.lock().await;
        // A refresh ran while this call waited: its outcome is this call's, so a failed one is
        // never tried again with the same refresh token.
        if self.refreshes.load(Ordering::SeqCst) != before {
            return self.worked.load(Ordering::SeqCst);
        }
        match self.token() {
            Ok(now) if now != rejected => true,
            Ok(_) => {
                let worked = self.refresh_file().await.unwrap_or(false);
                self.worked.store(worked, Ordering::SeqCst);
                self.refreshes.fetch_add(1, Ordering::SeqCst);
                worked
            }
            // An unreadable token file is a sign-in that can't be refreshed, never a hang.
            Err(_) => false,
        }
    }

    async fn refresh_file(&self) -> Result<bool, String> {
        let text = std::fs::read_to_string(&self.file).map_err(|e| e.to_string())?;
        let mut kept: Map<String, Value> =
            serde_json::from_str(&text).map_err(|e| e.to_string())?;
        let field = |key: &str| {
            kept.get(key)
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .map(str::to_string)
        };
        let (Some(refresh_token), Some(client_id)) = (field("refresh_token"), field("client_id"))
        else {
            return Ok(false);
        };
        // `application/x-www-form-urlencoded`, as `URLSearchParams` writes it.
        let form = form_urlencoded::Serializer::new(String::new())
            .extend_pairs([
                ("grant_type", "refresh_token"),
                ("client_id", client_id.as_str()),
                ("refresh_token", refresh_token.as_str()),
                ("resource", "https://api.openai.com/v1"),
            ])
            .finish();
        let response = self
            .client
            .post(&self.token_url)
            .header("content-type", "application/x-www-form-urlencoded")
            .body(form)
            .send()
            .await;
        let Ok(response) = response else {
            return Ok(false);
        };
        if response.status() != 200 {
            return Ok(false);
        }
        let grant: Value = response.json().await.unwrap_or(Value::Null);
        let Some(access_token) = grant.get("access_token").and_then(Value::as_str) else {
            return Ok(false);
        };
        let rotated = grant
            .get("refresh_token")
            .and_then(Value::as_str)
            .unwrap_or(&refresh_token)
            .to_string();
        kept.insert("access_token".into(), Value::String(access_token.into()));
        kept.insert("refresh_token".into(), Value::String(rotated));
        write_private(&self.file, &Value::Object(kept).to_string()).map_err(|e| e.to_string())?;
        if let Ok(mut issued) = self.issued.lock() {
            *issued = Some(Issued {
                token: access_token.into(),
                renew_at: renew_at(&grant, access_token, now_ms()),
            });
        }
        Ok(true)
    }
}

/// Writes the token file readable by its owner only, as TS writes it (`mode: 0o600`): whole into
/// a file beside it, then renamed over it, so a call reading it at the same time on another thread
/// sees the old token or the new one, never half a file.
fn write_private(file: &Path, text: &str) -> std::io::Result<()> {
    let name = file
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let next = file.with_file_name(format!(".{name}.{}.new", std::process::id()));
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    std::io::Write::write_all(&mut options.open(&next)?, text.as_bytes())?;
    std::fs::rename(&next, file)
}

/// Epoch milliseconds with their fraction, as JS's `Date.now()` and `performance` give them.
pub(super) fn now_ms() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64() * 1000.0)
}

/// The sign-in a developer keeps on their Mac: what the Mac sign-in spike wrote.
#[derive(Debug, Clone, PartialEq)]
pub struct TokenFile {
    /// The access token.
    pub access_token: String,
}

/// The token file, refused when it is missing or has no access token. The error never quotes the
/// file, which can hold a token.
pub fn read_token_file(file: &Path) -> Result<TokenFile, String> {
    let shown = file.display();
    let text = std::fs::read_to_string(file).map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            format!("{shown} does not exist")
        } else {
            format!("{shown} is not a JSON sign-in")
        }
    })?;
    let kept: Value =
        serde_json::from_str(&text).map_err(|_| format!("{shown} is not a JSON sign-in"))?;
    match kept.get("access_token").and_then(Value::as_str) {
        Some(token) if !token.is_empty() => Ok(TokenFile {
            access_token: token.into(),
        }),
        _ => Err(format!("{shown} has no access_token")),
    }
}

/// When to renew a token just given at `now` (ms): a minute before its life ends, or halfway
/// through a life under two minutes. The life is the grant's `expires_in`, else the token's own
/// `exp - iat`, else the time to its `exp` by this clock when that is still ahead.
fn renew_at(grant: &Value, token: &str, now: f64) -> Option<f64> {
    let claims = claims(token);
    let claim = |key: &str| claims.as_ref()?.get(key)?.as_f64();
    let life = grant
        .get("expires_in")
        .and_then(Value::as_f64)
        .or_else(|| Some(claim("exp")? - claim("iat").unwrap_or(now / 1000.0)))
        .filter(|seconds| *seconds > 0.0)?
        * 1000.0;
    Some(now + (life - 60_000.0).max(life / 2.0))
}

/// Whether an access token is a JWT whose `exp` is less than a minute from `now` (ms). A token that
/// is not a JWT is left to the 401 path.
pub fn expired(token: &str, now: f64) -> bool {
    claims(token)
        .and_then(|c| c.get("exp")?.as_f64())
        .is_some_and(|exp| exp * 1000.0 < now + 60_000.0)
}

/// A JWT's claims, unverified; `None` for a token that is not a JWT.
fn claims(token: &str) -> Option<Value> {
    let lenient = base64::engine::GeneralPurpose::new(
        &base64::alphabet::URL_SAFE,
        base64::engine::GeneralPurposeConfig::new()
            .with_decode_padding_mode(base64::engine::DecodePaddingMode::Indifferent)
            .with_decode_allow_trailing_bits(true),
    );
    // Node's `base64url` reads the standard alphabet's `+` and `/` too.
    let part = token.split('.').nth(1)?.replace('+', "-").replace('/', "_");
    serde_json::from_slice(&lenient.decode(part).ok()?).ok()
}

/// A refused call's status and its error's code, never anything about the account.
async fn end_of(response: reqwest::Response, now: f64) -> CallEnd {
    let status = response.status().as_u16();
    let headers = response.headers().clone();
    let text = response.text().await.unwrap_or_default();
    let error = serde_json::from_str::<Value>(&text)
        .ok()
        .and_then(|body| body.get("error").cloned())
        .filter(Value::is_object);
    let resets_at = if status == 429 {
        reset_of(error.as_ref(), &headers, now)
    } else {
        None
    };
    // What the plan's 429 really carries is not documented (AGT-169): a developer sees it whole
    // once, on stderr, to name the fields the next change should read.
    if status == 429 && resets_at.is_none() {
        let start: String = text.chars().take(2000).collect();
        eprintln!(
            "ChatGPT 429 with no reset time: {} {start}",
            limit_headers(&headers)
        );
    }
    let text_of = |key: &str| {
        error
            .as_ref()
            .and_then(|e| e.get(key))
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
    };
    CallEnd {
        status,
        code: text_of("code"),
        message: text_of("message"),
        resets_at,
    }
}

/// When a 429's limit resets, in Unix seconds: the body's `resets_at` or `resets_in_seconds`, else
/// a spent `x-codex-*` window's reset (its used percent at 100 or more), else `retry-after` in
/// seconds or as a date. `None` when the answer names none of them. `now` is in ms.
pub fn reset_of(error: Option<&Value>, headers: &HeaderMap, now: f64) -> Option<f64> {
    let at = |seconds: f64| (now / 1000.0 + seconds).ceil();
    let usable = |n: f64| (n.is_finite() && n >= 0.0).then_some(n);
    let body = |key: &str| {
        error
            .and_then(|e| e.get(key))
            .and_then(Value::as_f64)
            .and_then(usable)
    };
    let header = |name: &str| {
        let value = headers.get(name)?.to_str().ok()?;
        if str::trim(value).is_empty() {
            return None;
        }
        value.trim().parse().ok().and_then(usable)
    };
    if let Some(when) = body("resets_at").or_else(|| body("resets_in_seconds").map(at)) {
        return Some(when);
    }
    let spent = ["primary", "secondary"]
        .iter()
        .filter(|window| header(&format!("x-codex-{window}-used-percent")).unwrap_or(0.0) >= 100.0)
        .filter_map(|window| {
            header(&format!("x-codex-{window}-reset-at"))
                .or_else(|| header(&format!("x-codex-{window}-reset-after-seconds")).map(at))
        })
        .fold(None, |most: Option<f64>, t| {
            Some(most.map_or(t, |m| m.max(t)))
        });
    if spent.is_some() {
        return spent;
    }
    let retry = headers.get("retry-after")?.to_str().ok()?;
    if !str::trim(retry).is_empty()
        && let Some(seconds) = retry.trim().parse().ok().and_then(usable)
    {
        return Some(at(seconds));
    }
    // An HTTP date in its IMF form, the one servers send; `Date.parse` also reads the obsolete
    // RFC 850 and asctime forms, which this leaves as no reset time.
    jiff::fmt::rfc2822::parse(str::trim(retry))
        .ok()
        .map(|time| (time.timestamp().as_millisecond() as f64 / 1000.0).ceil())
}

/// The headers of an answer that can speak of a limit, as `name: value` pairs, for stderr.
fn limit_headers(headers: &HeaderMap) -> String {
    let kept: Vec<String> = headers
        .iter()
        .filter(|(name, _)| {
            let name = name.as_str();
            name == "retry-after"
                || name.starts_with("x-codex-")
                || name.starts_with("x-ratelimit-")
        })
        .map(|(name, value)| format!("{name}: {}", value.to_str().unwrap_or("")))
        .collect();
    if kept.is_empty() {
        "[no limit headers]".into()
    } else {
        format!("[{}]", kept.join("; "))
    }
}

/// Each SSE event's `data:` payload, its lines joined, verbatim (TS `sseData`). Line ends are made
/// plain on the whole buffer, so a CRLF split between two chunks still ends an event.
#[derive(Default)]
struct SseData {
    buffer: Vec<u8>,
}

impl SseData {
    fn feed(&mut self, chunk: &[u8]) -> Vec<String> {
        self.buffer.extend_from_slice(chunk);
        self.buffer = plain_line_ends(&self.buffer);
        let mut payloads = Vec::new();
        while let Some(end) = self.buffer.windows(2).position(|w| w == b"\n\n") {
            let event: Vec<u8> = self.buffer.drain(..end + 2).take(end).collect();
            payloads.extend(data_of(&String::from_utf8_lossy(&event)));
        }
        payloads
    }

    /// A last event with no blank line after it.
    fn finish(self) -> Option<String> {
        data_of(&String::from_utf8_lossy(&plain_line_ends(&self.buffer)))
    }
}

/// `\r\n` as `\n`. A `\r` at the end is kept, since its `\n` may come in the next chunk.
fn plain_line_ends(bytes: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(bytes.len());
    for (i, b) in bytes.iter().enumerate() {
        if *b == b'\r' && bytes.get(i + 1) == Some(&b'\n') {
            continue;
        }
        out.push(*b);
    }
    out
}

fn data_of(event: &str) -> Option<String> {
    let data: Vec<&str> = event
        .split('\n')
        .filter_map(|line| line.strip_prefix("data:"))
        .map(|line| line.strip_prefix(' ').unwrap_or(line))
        .collect();
    (!data.is_empty()).then(|| data.join("\n"))
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use axum::Router;
    use axum::http::{HeaderMap as Headers, StatusCode};
    use axum::routing::post;
    use serde_json::json;

    use super::*;

    type Answer =
        Arc<dyn Fn(Option<String>) -> (u16, Vec<(&'static str, String)>, String) + Send + Sync>;

    /// A fake ChatGPT on this machine: `answer` gets each call's `authorization`; the token
    /// endpoint answers `grant` after 20 ms. Counts calls and refreshes.
    struct Fake {
        url: String,
        token_url: String,
        calls: Arc<AtomicUsize>,
        refreshes: Arc<AtomicUsize>,
        /// Each call's session headers, in [`SESSION_HEADERS`]' order.
        sessions: Arc<Mutex<Vec<[Option<String>; 2]>>>,
    }

    async fn fake(answer: Answer, grant: (u16, String)) -> Fake {
        let (calls, refreshes) = (Arc::new(AtomicUsize::new(0)), Arc::new(AtomicUsize::new(0)));
        let (c, r) = (calls.clone(), refreshes.clone());
        let sessions = Arc::new(Mutex::new(Vec::new()));
        let heard = sessions.clone();
        let app = Router::new()
            .route(
                "/v1/responses",
                post(move |headers: Headers| {
                    let answer = answer.clone();
                    c.fetch_add(1, Ordering::SeqCst);
                    heard.lock().unwrap().push(SESSION_HEADERS.map(|name| {
                        let value = headers.get(name)?.to_str().ok()?;
                        Some(value.to_string())
                    }));
                    async move {
                        let auth = headers
                            .get("authorization")
                            .and_then(|v| v.to_str().ok())
                            .map(str::to_string);
                        let (status, extra, body) = answer(auth);
                        let mut out = Headers::new();
                        for (name, value) in extra {
                            out.insert(name, value.parse().unwrap());
                        }
                        (StatusCode::from_u16(status).unwrap(), out, body)
                    }
                }),
            )
            .route(
                "/oauth/token",
                post(move || {
                    r.fetch_add(1, Ordering::SeqCst);
                    let grant = grant.clone();
                    async move {
                        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
                        (StatusCode::from_u16(grant.0).unwrap(), grant.1)
                    }
                }),
            );
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let at = listener.local_addr().unwrap();
        tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        Fake {
            url: format!("http://{at}/v1/responses"),
            token_url: format!("http://{at}/oauth/token"),
            calls,
            refreshes,
            sessions,
        }
    }

    fn token_file(content: Value) -> PathBuf {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let n = NEXT.fetch_add(1, Ordering::SeqCst);
        let dir = std::env::temp_dir().join(format!("nat20-token-{}-{n}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("chatgpt.json");
        std::fs::write(&file, content.to_string()).unwrap();
        file
    }

    fn transport(file: &Path, fake: &Fake) -> Arc<DirectTransport> {
        let client = crate::http::builder().no_proxy().build().unwrap();
        Arc::new(DirectTransport::with(
            file,
            client,
            &fake.url,
            &fake.token_url,
        ))
    }

    async fn read(transport: &DirectTransport) -> (Vec<CallItem>, CallEnd) {
        let mut call = transport.post(&json!({"a": 1}), CancellationToken::new());
        let mut items = Vec::new();
        while let Some(item) = call.items.recv().await {
            items.push(item);
        }
        (items, call.done.await.unwrap())
    }

    fn jwt(exp: f64) -> String {
        let claims = base64::engine::general_purpose::URL_SAFE_NO_PAD
            .encode(json!({"exp": exp}).to_string());
        format!("h.{claims}.s")
    }

    const OK: &str = "data: {\"type\":\"response.completed\"}\n\n";

    #[tokio::test]
    async fn it_posts_with_the_token_from_its_file_and_streams_each_payload_verbatim() {
        let seen = Arc::new(Mutex::new(Vec::new()));
        let heard = seen.clone();
        let answer: Answer = Arc::new(move |auth| {
            heard.lock().unwrap().push(auth);
            (
                200,
                vec![],
                "event: x\r\ndata: {\"a\":1}\r\n\r\ndata: one\ndata:two\n\ndata: last".into(),
            )
        });
        let fake = fake(answer, (400, "{}".into())).await;
        let file = token_file(json!({"access_token": "test-token"}));
        let (items, end) = read(&transport(&file, &fake)).await;
        let payloads: Vec<CallItem> = ["{\"a\":1}", "one\ntwo", "last"]
            .iter()
            .map(|p| CallItem::Data((*p).into()))
            .collect();
        assert_eq!(items, payloads);
        assert_eq!(end, CallEnd::of(200, None));
        assert_eq!(
            *seen.lock().unwrap(),
            vec![Some("Bearer test-token".to_string())]
        );
    }

    /// A body's session goes in both headers, on the try after a 401 too; a body with none sends
    /// neither.
    #[tokio::test]
    async fn a_bodys_session_goes_in_the_headers_of_every_try() {
        let answer: Answer = Arc::new(|auth| match auth.as_deref() {
            Some("Bearer new") => (200, vec![], OK.into()),
            _ => (401, vec![], "{}".into()),
        });
        let grant = json!({"access_token": "new", "refresh_token": "r2"}).to_string();
        let fake = fake(answer, (200, grant)).await;
        let file = token_file(json!({
            "access_token": "old", "refresh_token": "r1", "client_id": "c",
        }));
        let transport = transport(&file, &fake);
        let body = json!({"prompt_cache_key": "s1"});
        let call = transport.post(&body, CancellationToken::new());
        assert_eq!(call.done.await.unwrap(), CallEnd::of(200, None));
        read(&transport).await;
        let both = [Some("s1".to_string()), Some("s1".to_string())];
        assert_eq!(
            *fake.sessions.lock().unwrap(),
            [both.clone(), both, [None, None]]
        );
    }

    #[test]
    fn a_crlf_split_between_chunks_still_ends_an_event() {
        let mut sse = SseData::default();
        assert!(sse.feed(b"data: a\r").is_empty());
        assert_eq!(sse.feed(b"\n\r\ndata: b"), vec!["a".to_string()]);
        assert_eq!(sse.finish(), Some("b".to_string()));
    }

    #[tokio::test]
    async fn it_refreshes_once_for_401s_that_come_together_and_keeps_the_rotated_token() {
        let answer: Answer = Arc::new(|auth| {
            if auth.as_deref() == Some("Bearer new") {
                (200, vec![], OK.into())
            } else {
                (401, vec![], "{}".into())
            }
        });
        let fake = fake(
            answer,
            (
                200,
                json!({"access_token": "new", "refresh_token": "R2"}).to_string(),
            ),
        )
        .await;
        let file = token_file(
            json!({"access_token": "old", "refresh_token": "R1", "client_id": "oaiapp_1"}),
        );
        let direct = transport(&file, &fake);
        let ends = futures_util::future::join_all((0..3).map(|_| read(&direct))).await;
        assert!(
            ends.iter().all(|(_, end)| *end == CallEnd::of(200, None)),
            "{ends:?}"
        );
        assert_eq!(fake.refreshes.load(Ordering::SeqCst), 1);
        let kept: Value = serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
        assert_eq!(kept["refresh_token"], "R2");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt as _;
            let mode = std::fs::metadata(&file).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o600, "the rotated token is its owner's only");
        }
        assert_eq!(
            kept["client_id"], "oaiapp_1",
            "the rest of the file is kept"
        );
    }

    #[tokio::test]
    async fn a_refresh_that_fails_is_tried_once_for_401s_that_come_together() {
        let answer: Answer = Arc::new(|_| (401, vec![], "{}".into()));
        let fake = fake(answer, (400, "{}".into())).await;
        let file = token_file(
            json!({"access_token": "old", "refresh_token": "R1", "client_id": "oaiapp_1"}),
        );
        let direct = transport(&file, &fake);
        let ends = futures_util::future::join_all((0..3).map(|_| read(&direct))).await;
        assert!(ends.iter().all(|(_, end)| end.status == 401), "{ends:?}");
        assert_eq!(
            fake.refreshes.load(Ordering::SeqCst),
            1,
            "the refresh token is spent once"
        );
    }

    #[tokio::test]
    async fn it_refreshes_a_token_past_its_expiry_before_the_call() {
        let now = now_ms() / 1000.0;
        assert!(expired(&jwt(now - 10.0), now_ms()));
        assert!(!expired(&jwt(now + 3600.0), now_ms()));
        assert!(
            !expired("not-a-jwt", now_ms()),
            "a token that is no JWT is left to the 401 path"
        );
        let fresh = jwt(now + 3600.0);
        let wanted = format!("Bearer {fresh}");
        let answer: Answer = Arc::new(move |auth| {
            if auth.as_deref() == Some(wanted.as_str()) {
                (200, vec![], OK.into())
            } else {
                (400, vec![], "{}".into())
            }
        });
        let grant = json!({"access_token": fresh, "refresh_token": "R2"}).to_string();
        let fake = fake(answer, (200, grant)).await;
        let file = token_file(
            json!({"access_token": jwt(now - 10.0), "refresh_token": "R1", "client_id": "oaiapp_1"}),
        );
        assert_eq!(
            read(&transport(&file, &fake)).await.1,
            CallEnd::of(200, None)
        );
        assert!(
            std::fs::read_to_string(&file)
                .unwrap()
                .contains("\"refresh_token\":\"R2\"")
        );
    }

    /// A run longer than a token's life (AGT-194): the token this transport was given is renewed
    /// too once it has lived, and only then.
    #[tokio::test]
    async fn a_token_it_was_given_is_renewed_when_its_life_ends() {
        let answer: Answer = Arc::new(|_| (200, vec![], OK.into()));
        // A token of two seconds, already past its `exp` by this machine's clock, which runs ahead.
        let ahead = jwt(now_ms() / 1000.0 - 600.0);
        let grant = json!({"access_token": ahead, "refresh_token": "R2", "expires_in": 2});
        let fake = fake(answer, (200, grant.to_string())).await;
        let file = token_file(json!({
            "access_token": jwt(now_ms() / 1000.0 - 10.0),
            "refresh_token": "R1",
            "client_id": "oaiapp_1"
        }));
        let direct = transport(&file, &fake);
        for _ in 0..3 {
            assert_eq!(read(&direct).await.1, CallEnd::of(200, None));
        }
        assert_eq!(
            fake.refreshes.load(Ordering::SeqCst),
            1,
            "a clock running ahead spends no refresh token on a token just given"
        );
        tokio::time::sleep(std::time::Duration::from_millis(1100)).await;
        assert_eq!(read(&direct).await.1, CallEnd::of(200, None));
        assert_eq!(
            fake.refreshes.load(Ordering::SeqCst),
            2,
            "the token's life is over, so it is renewed before the call"
        );
    }

    /// The life comes from the grant, else from the token's own claims; with neither, the token is
    /// left to the 401 path.
    #[test]
    fn a_given_token_is_renewed_a_minute_before_its_life_ends() {
        let claims = base64::engine::general_purpose::URL_SAFE_NO_PAD
            .encode(json!({"iat": 100, "exp": 3700}).to_string());
        let hour = format!("h.{claims}.s");
        assert_eq!(renew_at(&json!({}), &hour, 0.0), Some(3_540_000.0));
        let grant = json!({"expires_in": 600});
        assert_eq!(renew_at(&grant, &hour, 1000.0), Some(541_000.0));
        assert_eq!(
            renew_at(&json!({"expires_in": 60}), "x", 0.0),
            Some(30_000.0)
        );
        assert_eq!(renew_at(&json!({}), "not-a-jwt", 0.0), None);
        assert_eq!(renew_at(&json!({}), &jwt(120.0), 0.0), Some(60_000.0));
        assert_eq!(
            renew_at(&json!({}), &jwt(120.0), 200_000.0),
            None,
            "past its `exp` by a clock that may run ahead"
        );
    }

    #[tokio::test]
    async fn an_expired_token_whose_refresh_fails_is_a_sign_in_and_never_sent() {
        let answer: Answer = Arc::new(|_| (400, vec![], "{}".into()));
        let fake = fake(answer, (400, "{}".into())).await;
        let stale = jwt(now_ms() / 1000.0 - 10.0);
        let file = token_file(
            json!({"access_token": stale, "refresh_token": "R1", "client_id": "oaiapp_1"}),
        );
        let direct = transport(&file, &fake);
        assert_eq!(read(&direct).await.1, CallEnd::of(401, None));
        assert_eq!(
            fake.calls.load(Ordering::SeqCst),
            0,
            "the stale token is never sent"
        );
        assert_eq!(direct.sign_in_fix().as_deref(), Some(SIGN_IN_FIX));
    }

    #[tokio::test]
    async fn a_plan_limit_says_when_it_resets_from_the_body_or_the_headers() {
        let code = "subscription_sharing_usage_limit_exceeded";
        let body = json!({"error": {"code": code, "message": "limit", "resets_at": 1_765_000_000}})
            .to_string();
        let answer: Answer = Arc::new(move |_| (429, vec![], body.clone()));
        let fake = fake(answer, (400, "{}".into())).await;
        let file = token_file(json!({"access_token": "t"}));
        let end = read(&transport(&file, &fake)).await.1;
        assert_eq!(
            (
                end.status,
                end.code.as_deref(),
                end.message.as_deref(),
                end.resets_at
            ),
            (429, Some(code), Some("limit"), Some(1_765_000_000.0))
        );

        let now = 1_000_000_000_000.0;
        let h = |pairs: &[(&'static str, &str)]| {
            let mut map = HeaderMap::new();
            for (name, value) in pairs {
                map.insert(*name, value.parse().unwrap());
            }
            map
        };
        assert_eq!(
            reset_of(Some(&json!({"resets_in_seconds": 90})), &h(&[]), now),
            Some(1_000_000_090.0)
        );
        let windows = h(&[
            ("x-codex-primary-used-percent", "40"),
            ("x-codex-primary-reset-after-seconds", "60"),
            ("x-codex-secondary-used-percent", "100"),
            ("x-codex-secondary-reset-after-seconds", "3600"),
        ]);
        assert_eq!(reset_of(None, &windows, now), Some(1_000_003_600.0));
        let at = h(&[
            ("x-codex-primary-used-percent", "100"),
            ("x-codex-primary-reset-at", "1000000500"),
        ]);
        assert_eq!(reset_of(None, &at, now), Some(1_000_000_500.0));
        assert_eq!(
            reset_of(None, &h(&[("retry-after", "120")]), now),
            Some(1_000_000_120.0)
        );
        let date = h(&[("retry-after", "Sun, 09 Sep 2001 01:50:00 GMT")]);
        assert_eq!(reset_of(None, &date, now), Some(1_000_000_200.0));
        let neither = h(&[("retry-after", "soon")]);
        assert_eq!(
            reset_of(Some(&json!({"resets_in_seconds": -5})), &neither, now),
            None
        );
    }

    #[test]
    fn the_token_file_is_refused_without_quoting_it() {
        let missing = std::env::temp_dir().join("nat20-no-such-token.json");
        assert_eq!(
            read_token_file(&missing).unwrap_err(),
            format!("{} does not exist", missing.display())
        );
        let file = token_file(json!({"refresh_token": "secret"}));
        assert_eq!(
            read_token_file(&file).unwrap_err(),
            format!("{} has no access_token", file.display())
        );
        std::fs::write(&file, "secret-token-not-json").unwrap();
        let error = read_token_file(&file).unwrap_err();
        assert!(!error.contains("secret"), "{error}");
    }
}
