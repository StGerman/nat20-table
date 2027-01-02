//! A host of many games (CON-169): its routes as `contract/seat/host/*.jsonl` has them, and what
//! becomes of its games, which are short shell scripts here. Real games on a real host are in
//! nat20-cli's tests (CON-170).

use std::{
    path::{Path, PathBuf},
    time::Duration,
};

use nat20_lobby::host::{self, HostConfig};
use serde_json::{Value, json};
use tokio::{net::TcpListener, task::JoinHandle};
use tokio_util::sync::CancellationToken;

const PASS: &str = "the host's pass";

/// Plays until it is told to stop.
const PLAYS: &str = "trap 'echo \"$NAT20_ORDER\" > \"$OUT/stopped-$NAT20_GAME_PASS\"; exit' TERM
echo $$ > \"$NAT20_HOME/pid\"
while :; do sleep 0.05; done";

/// A host that plays `script`, and the folder it is in.
struct House {
    dir: PathBuf,
    at: String,
    stop: CancellationToken,
    kept: JoinHandle<()>,
}

impl Drop for House {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn root() -> bool {
    rustix::process::geteuid().is_root()
}

impl House {
    async fn open(name: &str, script: &str, most: usize, empty: Duration) -> Self {
        let dir = std::env::temp_dir().join(format!("nat20-host-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("out")).unwrap();
        // The games' users write here what the test reads.
        std::fs::set_permissions(
            dir.join("out"),
            std::os::unix::fs::PermissionsExt::from_mode(0o777),
        )
        .unwrap();
        let out = format!("OUT={}; {script}", dir.join("out").display());
        let config = HostConfig {
            game: ("/bin/sh".into(), vec!["-c".into(), out]),
            pass: PASS.into(),
            lobby: "http://127.0.0.1:9".into(),
            home: dir.join("games"),
            most,
            empty,
            grace: Duration::from_secs(2),
            first_user: root().then_some(host::FIRST_USER),
        };
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let at = format!("http://{}", listener.local_addr().unwrap());
        let stop = CancellationToken::new();
        let stopping = stop.clone();
        let kept =
            tokio::spawn(async move { host::run(config, listener, stopping).await.unwrap() });
        House {
            dir,
            at,
            stop,
            kept,
        }
    }

    async fn ask(&self, method: &str, path: &str, pass: &str, body: Option<&Value>) -> Value {
        let http = nat20_table::http::builder().no_proxy().build().unwrap();
        let url = format!("{}{path}", self.at);
        let mut asked = http.request(method.parse().unwrap(), url);
        if !pass.is_empty() {
            asked = asked.bearer_auth(pass);
        }
        if let Some(body) = body {
            asked = asked.json(body);
        }
        let answer = asked.send().await.unwrap();
        let status = answer.status().as_u16();
        json!({"status": status, "body": answer.json::<Value>().await.unwrap()})
    }

    async fn start(&self, table: &str) {
        let order = json!({"table": table, "account": "a1", "play": {"kind": "arrivals"}, "language": "en"});
        let game = json!({"order": order, "pass": table});
        let got = self.ask("POST", "/games", PASS, Some(&game)).await;
        assert_eq!(got["status"], 200, "{got}");
    }

    async fn tables(&self) -> Value {
        self.ask("GET", "/games", PASS, None).await["body"]["tables"].take()
    }

    async fn runs(&self, tables: &[&str]) {
        for _ in 0..200 {
            if self.tables().await == json!(tables) {
                return;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        panic!("{tables:?}: not in ten seconds");
    }

    /// What a game wrote, once it has.
    async fn wrote(&self, file: &str) -> String {
        for _ in 0..200 {
            let text = std::fs::read_to_string(self.dir.join(file)).unwrap_or_default();
            if text.ends_with('\n') {
                return text.trim().to_owned();
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        panic!("{file}: not in ten seconds");
    }
}

const LONG: Duration = Duration::from_secs(600);

#[tokio::test]
async fn the_fixture_replays_exactly() {
    let house = House::open("fixture", PLAYS, 2, LONG).await;
    let path = "../../contract/seat/host/games.jsonl";
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    for (index, line) in std::fs::read_to_string(path).unwrap().lines().enumerate() {
        let step: Value = serde_json::from_str(line).unwrap();
        let call = &step["host"];
        let text = |key: &str| call[key].as_str().unwrap_or_default();
        let pass = text("token").replace("$PASS", PASS);
        let got = house.ask(text("method"), text("path"), &pass, call.get("body"));
        assert_eq!(got.await, step["answer"], "line {}", index + 1);
    }
}

/// A game that is killed ends alone; told to stop, the host has every other one put its story away.
#[tokio::test]
async fn a_game_falls_alone_and_a_host_goes_after_its_games() {
    let mut house = House::open("falls", PLAYS, 16, LONG).await;
    for table in ["t1", "t2", "t3"] {
        house.start(table).await;
    }
    let pid: i32 = house.wrote("games/1/pid").await.parse().unwrap();
    for other in ["games/0/pid", "games/2/pid"] {
        house.wrote(other).await;
    }
    let pid = rustix::process::Pid::from_raw(pid).unwrap();
    rustix::process::kill_process(pid, rustix::process::Signal::KILL).unwrap();
    house.runs(&["t1", "t3"]).await;
    assert!(!house.dir.join("games/1").exists(), "its folder goes too");

    house.stop.cancel();
    (&mut house.kept).await.unwrap();
    for table in ["t1", "t3"] {
        let order = house.wrote(&format!("out/stopped-{table}")).await;
        assert!(order.contains(table), "{order}");
    }
    assert!(!house.dir.join("out/stopped-t2").exists());
}

/// One that does not listen is ended by force, and what it started with it.
#[tokio::test]
async fn a_game_that_hangs_is_ended() {
    let script = "trap '' TERM; sleep 600 & echo $! > \"$OUT/child\"; wait; while :; do :; done";
    let house = House::open("hangs", script, 1, LONG).await;
    house.start("t1").await;
    let child: i32 = house.wrote("out/child").await.parse().unwrap();
    let got = house.ask("DELETE", "/games/t1", PASS, None).await;
    assert_eq!(got["body"], json!({"tables": []}));
    let child = rustix::process::Pid::from_raw(child).unwrap();
    for _ in 0..100 {
        // Gone, or a zombie its new parent has not looked at.
        let stat = std::fs::read_to_string(format!("/proc/{}/stat", child.as_raw_nonzero()));
        let left = match stat {
            Ok(stat) => !stat.contains(") Z "),
            Err(_) => rustix::process::test_kill_process(child).is_ok(),
        };
        if !left {
            return;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("what it started lives on");
}

/// With no game for a while it goes by itself; a game holds it.
#[tokio::test]
async fn an_empty_host_goes() {
    let mut house = House::open("empty", PLAYS, 1, Duration::from_millis(300)).await;
    house.start("t1").await;
    tokio::time::sleep(Duration::from_millis(900)).await;
    assert_eq!(house.tables().await, json!(["t1"]));
    house.ask("DELETE", "/games/t1", PASS, None).await;
    let gone = tokio::time::timeout(Duration::from_secs(10), &mut house.kept);
    gone.await.unwrap().unwrap();
}

/// A game has its own order and pass, not the host's, and its folder is shut to the others. Where
/// the tests run as root, as a host does on Fly, each game is a user of its own and is refused.
#[tokio::test]
async fn a_game_cannot_read_its_neighbour() {
    let script = "echo \"$NAT20_GAME_PASS\" > \"$NAT20_HOME/secret\"
env > \"$OUT/env-$NAT20_GAME_PASS.part\"; echo >> \"$OUT/env-$NAT20_GAME_PASS.part\"
mv \"$OUT/env-$NAT20_GAME_PASS.part\" \"$OUT/env-$NAT20_GAME_PASS\"
if [ \"$NAT20_GAME_PASS\" = t2 ]; then
  { cat \"$NAT20_HOME/../0/secret\" || echo refused; } > \"$OUT/neighbour\" 2>/dev/null
fi
while :; do sleep 0.05; done";
    let house = House::open("neighbour", script, 2, LONG).await;
    house.start("t1").await;
    house.wrote("games/0/secret").await;
    let env = house.wrote("out/env-t1").await;
    assert!(!env.contains(PASS), "{env}");
    let folder = std::fs::metadata(house.dir.join("games/0")).unwrap();
    use std::os::unix::fs::{MetadataExt, PermissionsExt};
    assert_eq!(folder.permissions().mode() & 0o777, 0o700);

    house.start("t2").await;
    let read = house.wrote("out/neighbour").await;
    if root() {
        assert_eq!(folder.uid(), host::FIRST_USER);
        assert_eq!(read, "refused");
    }
}
