//! A story outlives the server it is played on (saves design §7, CON-148): the server is killed in
//! the middle of a beat, another starts in the same home, and the phone's old link sits down at the
//! same turn. The server is the real `nat20 serve`; the phone, and the model it hands to the table,
//! are this test's.

use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use reqwest::{Method, StatusCode, Url};
use serde_json::{Value, json};
use tokio::net::TcpStream;
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream, tungstenite};
use tungstenite::Message;

const TOLD: &str = "The wheel stands still.";
const ASKED: &str = "I look at the wheel and count its teeth.";
const PATIENCE: Duration = Duration::from_secs(60);

/// A Mac: a home folder, and a checkout with runs of its own.
struct Mac {
    dir: PathBuf,
}

impl Mac {
    fn new(name: &str) -> Mac {
        let dir = format!("nat20-stories-{name}-{}", std::process::id());
        let dir = std::env::temp_dir().join(dir);
        let _ = std::fs::remove_dir_all(&dir);
        let checkout = dir.join("checkout");
        std::fs::create_dir_all(&checkout).unwrap();
        let real = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let real = real.canonicalize().unwrap();
        for entry in std::fs::read_dir(&real).unwrap() {
            let name = entry.unwrap().file_name();
            let known = name.to_string_lossy();
            if known != "runs" && known != "target" && !known.starts_with('.') {
                std::os::unix::fs::symlink(real.join(&name), checkout.join(&name)).unwrap();
            }
        }
        Mac { dir }
    }

    fn read(&self, file: &str) -> Option<Value> {
        let text = std::fs::read(self.dir.join("home").join(file)).ok()?;
        serde_json::from_slice(&text).ok()
    }

    async fn serve(&self) -> Server {
        let mut command = Command::new(env!("CARGO_BIN_EXE_nat20"));
        command.args(["serve", "--local", "--repo"]);
        command.arg(self.dir.join("checkout"));
        command.env("NAT20_HOME", self.dir.join("home"));
        for key in ["LANGFUSE_PUBLIC_KEY", "LANGFUSE_SECRET_KEY"] {
            command.env_remove(key);
        }
        let process = command.stdout(Stdio::null()).spawn().unwrap();
        let id = process.id();
        let mut server = Server {
            process,
            port: 0,
            admin: String::new(),
        };
        let started = async {
            loop {
                if let Some(file) = self.read("server.json").filter(|file| file["pid"] == id) {
                    server.port = u16::try_from(file["port"].as_u64().unwrap()).unwrap();
                    server.admin = file["token"].as_str().unwrap().to_owned();
                    break;
                }
                tokio::time::sleep(Duration::from_millis(50)).await;
            }
        };
        let started = tokio::time::timeout(PATIENCE, started).await;
        started.expect("the server starts");
        server
    }

    /// The stories' files.
    fn stories(&self) -> Vec<Value> {
        let files = std::fs::read_dir(self.dir.join("home/stories")).unwrap();
        let paths = files.map(|file| file.unwrap().path());
        let stories = paths.filter(|path| path.extension().is_some_and(|x| x == "json"));
        let read = |path| serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
        stories.map(read).collect()
    }

    /// The one run's folder.
    fn run(&self) -> PathBuf {
        let mut runs = std::fs::read_dir(self.dir.join("checkout/runs")).unwrap();
        let run = runs.next().unwrap().unwrap().path();
        assert!(runs.next().is_none(), "one run");
        run
    }
}

impl Drop for Mac {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

struct Server {
    process: Child,
    port: u16,
    admin: String,
}

impl Drop for Server {
    /// Killed, as by a power cut: it writes nothing more.
    fn drop(&mut self) {
        self.process.kill().unwrap();
        self.process.wait().unwrap();
    }
}

impl Server {
    async fn admin(&self, method: Method, path: &str, body: &Value) -> (StatusCode, Value) {
        let client = nat20_table::http::builder().no_proxy().build().unwrap();
        let url = format!("http://127.0.0.1:{}/admin/tables{path}", self.port);
        let request = client.request(method, url).bearer_auth(&self.admin);
        let answer = request.json(body).send().await.unwrap();
        (answer.status(), answer.json().await.unwrap())
    }
}

type Socket = WebSocketStream<MaybeTlsStream<TcpStream>>;

async fn say(socket: &mut Socket, said: Value) {
    let said = Message::text(said.to_string());
    socket.send(said).await.unwrap();
}

/// The next message of one of `kinds`.
async fn next(socket: &mut Socket, kinds: &[&str]) -> Value {
    let found = async {
        loop {
            let heard = socket.next().await.expect("the table is there").unwrap();
            let Ok(heard) = serde_json::from_str::<Value>(heard.to_text().unwrap_or("")) else {
                continue;
            };
            if kinds.iter().any(|kind| heard["type"] == *kind) {
                return heard;
            }
        }
    };
    let found = tokio::time::timeout(PATIENCE, found).await;
    found.expect("the table speaks")
}

/// A phone that has a table's link, as it keeps it.
struct Phone {
    link: Url,
}

/// The phone at its table, and the run and events its page has.
struct Seated {
    seat: Socket,
    relay: Socket,
    run: Value,
    page: Vec<Value>,
}

impl Phone {
    fn said(&self, key: &str) -> String {
        let found = self.link.query_pairs().find(|(k, _)| k == key);
        found.expect("in the link").1.into_owned()
    }

    fn seat(&self) -> String {
        format!("seat?token={}", self.said("token"))
    }

    async fn knock(&self, door: &str) -> Result<Socket, tungstenite::Error> {
        let (host, port, table) = (self.said("host"), self.said("port"), self.said("table"));
        let url = format!("ws://{host}:{port}/table/{table}/{door}");
        Ok(tokio_tungstenite::connect_async(url).await?.0)
    }

    /// Knocks at a story that can't be opened now.
    async fn refused(&self, door: &str) {
        match self.knock(door).await.unwrap_err() {
            tungstenite::Error::Http(answer) => assert_eq!(answer.status(), 503),
            other => panic!("{other}"),
        }
    }

    /// Sits down: both sockets at once, as the app does, and the page from its first line.
    async fn sit(&self) -> Seated {
        let doors = [self.seat(), format!("relay?relay={}", self.said("relay"))];
        let (seat, relay) = tokio::join!(self.knock(&doors[0]), self.knock(&doors[1]));
        let (mut seat, mut relay) = (seat.unwrap(), relay.unwrap());
        let id = nat20_runtime::wires::relay();
        let wire = json!({"type": "hello", "wire": id.version, "hash": id.hash});
        say(&mut relay, wire).await;
        let hello = next(&mut seat, &["hello"]).await;
        say(&mut seat, json!({"type": "resume", "seq": 0})).await;
        let mut page = Vec::new();
        while page.len() < usize::try_from(hello["seq"].as_u64().unwrap_or(0)).unwrap() {
            page.push(next(&mut seat, &["event"]).await["event"].clone());
        }
        Seated {
            seat,
            relay,
            run: hello["run"].clone(),
            page,
        }
    }
}

impl Seated {
    /// Answers a call of the model's.
    async fn think(&mut self, call: &Value) {
        for answer in answers(&call["id"]) {
            say(&mut self.relay, answer).await;
        }
    }

    /// The call that thinks over what the player [`ASKED`], the calls before it answered: the
    /// words the player is offered are the model's too, and may come first.
    async fn thinking(&mut self) -> Value {
        loop {
            let call = next(&mut self.relay, &["call"]).await;
            if call.to_string().contains(ASKED) {
                return call;
            }
            self.think(&call).await;
        }
    }

    /// Answers the model's calls until the table asks the player something else than `answered`;
    /// gives the ask's id.
    async fn until_asked(&mut self, answered: Option<&Value>) -> Value {
        loop {
            tokio::select! {
                call = next(&mut self.relay, &["call"]) => self.think(&call).await,
                heard = next(&mut self.seat, &["event", "ask"]) => match &heard["type"] {
                    // The page has its answered asks too, each in its place.
                    kind if kind == "ask" => if Some(&heard["id"]) != answered {
                        return heard["id"].clone();
                    },
                    _ => self.page.push(heard["event"].clone()),
                },
            }
        }
    }
}

/// The model's whole answer to the call `id`, as the phone hands it back.
fn answers(id: &Value) -> [Value; 2] {
    let item = json!({"type": "message", "role": "assistant",
        "content": [{"type": "output_text", "text": TOLD}]});
    let data = json!({"type": "response.completed", "response": {
        "model": "gpt-6.2-sol",
        "output": [item],
        "usage": {"input_tokens": 10, "output_tokens": 2, "total_tokens": 12},
    }});
    [
        json!({"type": "event", "id": id, "data": data.to_string()}),
        json!({"type": "done", "id": id, "status": 200}),
    ]
}

/// A Mill just opened on `server`, its phone, and the table's first ask.
async fn playing(server: &Server) -> (Phone, Seated, Value) {
    let mill = json!({"source": {"kind": "adventure", "adventure": "the_silent_mill"}});
    let (_, opened) = server.admin(Method::POST, "", &mill).await;
    let link = opened["link"].as_str().expect("the table's link");
    let phone = Phone {
        link: Url::parse(link).unwrap(),
    };
    let mut seated = phone.sit().await;
    let ask = seated.until_asked(None).await;
    (phone, seated, ask)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_same_link_sits_down_at_the_same_turn_after_the_server_is_killed() {
    let mac = Mac::new("killed");
    let server = mac.serve().await;
    let (phone, mut before, ask) = playing(&server).await;
    let intent = json!({"kind": "text", "text": ASKED});
    let answer = json!({"type": "intent", "id": ask, "intent": intent});
    say(&mut before.seat, answer).await;
    // The table thinks over what the player said, and the server is gone.
    before.thinking().await;
    let port = server.port;
    drop(server);

    let server = mac.serve().await;
    assert_eq!(server.port, port, "a link names the port");
    let (_, listed) = server.admin(Method::GET, "", &Value::Null).await;
    assert_eq!(listed["tables"], json!([]), "nothing opens by itself");
    let (_, again) = server.admin(Method::GET, "/t1", &Value::Null).await;
    assert_eq!(again["link"].as_str(), Some(phone.link.as_str()));
    match phone.knock("seat?token=another").await.unwrap_err() {
        tungstenite::Error::Http(answer) => assert_eq!(answer.status(), 401),
        other => panic!("{other}"),
    }

    let mut after = phone.sit().await;
    assert_ne!(after.run, before.run, "the app draws the page anew");
    assert!(!after.page.is_empty(), "the page is there at once");
    let thinking = after.thinking().await;
    after.think(&thinking).await;
    let next_ask = after.until_asked(Some(&ask)).await;
    assert_eq!(after.page[..before.page.len()], before.page);

    let story = mac.dir.join("home/stories");
    let story = story.join(mac.run().file_name().unwrap());
    let story = std::fs::read_to_string(story.with_extension("json")).unwrap();
    let save = std::fs::read_to_string(mac.run().join("save.json")).unwrap();
    for token in [phone.said("token"), phone.said("relay")] {
        assert!(story.contains(&token));
        assert!(!save.contains(&token), "no token in a save (R9)");
    }

    // Put away by hand, it still waits for its phone.
    drop((after, before));
    let (stopped, _) = server.admin(Method::DELETE, "/t1", &Value::Null).await;
    assert_eq!(stopped, StatusCode::OK);
    let mut last = phone.sit().await;
    assert_eq!(last.until_asked(Some(&ask)).await, next_ask);
}

/// A story that can't be opened now says so and stays: it opens once what was in the way is gone.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_story_that_does_not_open_is_kept() {
    let mac = Mac::new("kept");
    let server = mac.serve().await;
    let (phone, mut seated, ask) = playing(&server).await;
    let quit = json!({"kind": "command", "name": "quit"});
    let answer = json!({"type": "intent", "id": ask, "intent": quit});
    say(&mut seated.seat, answer).await;
    next(&mut seated.seat, &["event"]).await;
    let ended = async {
        while server.admin(Method::GET, "/t1", &Value::Null).await.1["table"]["state"] != "ended" {
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    };
    let ended = tokio::time::timeout(PATIENCE, ended).await;
    ended.expect("the player quit");

    // Its table is still there, its game over: no place to sit down at.
    let (run, aside) = (mac.run(), mac.dir.join("aside"));
    std::fs::rename(&run, &aside).unwrap();
    let door = phone.seat();
    phone.refused(&door).await;
    std::fs::rename(&aside, &run).unwrap();

    // A disk that does not take the story's file: it stays as it was written before.
    let name = run.file_name().unwrap().to_str().unwrap();
    let blocked = mac.dir.join(format!("home/stories/{name}.json.new"));
    let written = mac.stories();
    std::fs::create_dir(&blocked).unwrap();
    phone.refused(&door).await;
    assert_eq!(mac.stories(), written);
    std::fs::remove_dir(&blocked).unwrap();

    // Nor does it open without a file its save stands on.
    let log = run.join("engine-log.jsonl");
    std::fs::rename(&log, &aside).unwrap();
    phone.refused(&door).await;
    std::fs::rename(&aside, &log).unwrap();

    let mut again = phone.sit().await;
    again.until_asked(None).await;
}

/// Reads `file` as JSON, lets `change` change it, and writes it back.
fn changed(file: &Path, change: impl FnOnce(&mut Value)) {
    let mut value = serde_json::from_slice(&std::fs::read(file).unwrap()).unwrap();
    change(&mut value);
    std::fs::write(file, value.to_string()).unwrap();
}

/// The rules changed while nobody played: the same dice now end otherwise. The story goes on from
/// the start of its scene in a run of its own, the player is told, and the record before it stays.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_story_whose_rules_changed_opens_at_its_scenes_start() {
    let mac = Mac::new("changed");
    let server = mac.serve().await;
    let (phone, before, _) = playing(&server).await;
    drop((server, before));
    let run = mac.run();
    let log = run.join("engine-log.jsonl");
    let answered = std::fs::read_to_string(&log).unwrap();
    let otherwise = answered.lines().map(|line| {
        // The server was killed as it wrote: its last line may be cut, and stays so.
        let Ok(mut line) = serde_json::from_str::<Value>(line) else {
            return line.to_owned();
        };
        if line["request"]["cmd"] == "load_scene" {
            line["response"]["log_head"] = json!(1);
        }
        line.to_string() + "\n"
    });
    std::fs::write(&log, otherwise.collect::<String>()).unwrap();

    let _server = mac.serve().await;
    // The page is there while the engine is asked again; then the table lets the phone go.
    let mut seat = phone.knock(&phone.seat()).await.unwrap();
    let closed = async { while matches!(seat.next().await, Some(Ok(m)) if !m.is_close()) {} };
    let closed = tokio::time::timeout(PATIENCE, closed).await;
    closed.expect("the table lets the phone go");
    assert_eq!(mac.stories()[0]["outdated"], true);

    let mut after = phone.sit().await;
    after.until_asked(None).await;
    assert_eq!(after.page[0]["title"], "This scene starts again");
    let stories = mac.stories();
    assert_eq!(stories.len(), 1);
    let goes_on = Path::new(stories[0]["run_dir"].as_str().unwrap());
    assert_ne!(goes_on, run);
    assert!(goes_on.join("save.json").exists() && log.exists());
    assert!(!run.join("save.json").exists() && !run.join("scene-save.json").exists());
}

/// An engine that refuses the saved party deletes nothing. A scene save of another format can't be
/// read: the page says so with both versions, and the story is forgotten. Its record stays.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_story_of_another_format_is_told_and_forgotten() {
    let mac = Mac::new("another");
    let server = mac.serve().await;
    let (phone, before, _) = playing(&server).await;
    drop((server, before));
    let run = mac.run();
    std::fs::write(run.join("save.json"), "another build's").unwrap();
    let scene = run.join("scene-save.json");
    let kept = std::fs::read(&scene).unwrap();
    changed(&scene, |save| {
        save["roster"]["characters"][0]["pregen"] = json!("nobody")
    });

    let server = mac.serve().await;
    phone.refused(&phone.seat()).await;
    assert_eq!(mac.run(), run, "no new run");
    assert!(scene.exists() && run.join("save.json").exists());
    assert_eq!(mac.stories().len(), 1);

    std::fs::write(&scene, kept).unwrap();
    changed(&scene, |save| {
        save["format"] = json!(0);
        save["build"]["number"] = json!("216");
        save["party"] = json!("what a build of long ago wrote here");
    });
    // A phone that is gone before its page came has read nothing.
    let mut gone = phone.knock(&phone.seat()).await.unwrap();
    next(&mut gone, &["hello"]).await;
    drop(gone);
    let mut seat = phone.knock(&phone.seat()).await.unwrap();
    next(&mut seat, &["hello"]).await;
    assert!(scene.exists() && mac.stories().len() == 1);
    say(&mut seat, json!({"type": "resume", "seq": 0})).await;
    let told = next(&mut seat, &["event"]).await;
    assert_eq!(told["event"]["kind"], "end");
    assert_eq!(told["event"]["story"], "lost");
    let text = told["event"]["text"].as_str().unwrap();
    assert!(
        text.contains("Your story in The Silent Mill can't be opened any more"),
        "{text}"
    );
    assert!(text.contains("from version 216"), "{text}");
    let forgotten = async {
        while scene.exists() {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    };
    let forgotten = tokio::time::timeout(PATIENCE, forgotten).await;
    forgotten.expect("the story is forgotten");
    assert!(mac.stories().is_empty() && run.join("transcript.jsonl").exists());
    drop(server);
}
