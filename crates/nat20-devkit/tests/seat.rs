//! `nat20-dev seat` at a replay table of a running server: the seat's address comes from the
//! admin answer (a seated table refused without `take`, a wrong token named as such); it prints
//! the table's `hello` and the replayed events raw; a line that is no move stays in the terminal;
//! the seat leaves when the input ends.

use std::{
    path::Path,
    sync::{Arc, Mutex},
    time::Duration,
};

use nat20_seat_contract::ServerFile;
use nat20_table::{art::ArtRoots, server};
use serde_json::Value;
use tokio::io::{AsyncWriteExt, BufReader};

const ADMIN: &str = "0123456789abcdef0123456789abcdef";

/// Removes the test's folder whether the test passes or not.
struct Folder(std::path::PathBuf);

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[tokio::test]
async fn the_terminal_seat_prints_the_table_raw() {
    let root = std::env::temp_dir().join(format!("nat20-devkit-seat-{}", std::process::id()));
    std::fs::create_dir_all(&root).unwrap();
    let _folder = Folder(root.clone());
    let running = server::start(server::ServerConfig {
        bind: [127, 0, 0, 1].into(),
        port: 0,
        link_host: "127.0.0.1".into(),
        admin_token: ADMIN.into(),
        art: ArtRoots::of_studio(&root),
        repo: root.clone(),
        runs: root.join("runs"),
        token_file: None,
        traces: None,
        remote: None,
        stories: None,
        account: None,
        stall_rounds: None,
    })
    .await
    .unwrap();
    let port = running.addr.port();
    let tape = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../contract/seat/goldens/place-pictures-ru.tape.jsonl");
    let _opened: Value = nat20_table::http::builder()
        .no_proxy()
        .build()
        .unwrap()
        .post(format!("http://127.0.0.1:{port}/admin/tables"))
        .bearer_auth(ADMIN)
        .json(&serde_json::json!({"source": {"kind": "replay", "tape": tape, "pace_ms": 0}}))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let file = |token: &str| ServerFile {
        port,
        token: token.into(),
        pid: 0,
    };
    let wrong = nat20_devkit::seat::seat_url_at(&file("not-the-token"), "t1", false)
        .await
        .expect_err("a wrong admin token");
    assert!(wrong.contains("admin token"), "{wrong}");
    let missing = nat20_devkit::seat::seat_url_at(&file(ADMIN), "t9", false)
        .await
        .expect_err("no table t9");
    assert!(missing.starts_with("table t9: "), "{missing}");
    let url = nat20_devkit::seat::seat_url_at(&file(ADMIN), "t1", false)
        .await
        .expect("the seat's address");
    assert!(url.starts_with(&format!("ws://127.0.0.1:{port}/table/t1/seat?token=")));

    let (mut typed, input) = tokio::io::duplex(1024);
    let printed = Arc::new(Mutex::new(Vec::<String>::new()));
    let lines = printed.clone();
    let seat = tokio::spawn(async move {
        nat20_devkit::seat::sit(&url, 0, BufReader::new(input), |l| {
            lines.lock().unwrap().push(l.to_owned())
        })
        .await
    });
    let seen = |what: &str| printed.lock().unwrap().iter().any(|l| l.contains(what));
    tokio::time::timeout(Duration::from_secs(10), async {
        while !(seen("\"type\":\"hello\"") && seen("places/wend/green.jpg")) {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .expect("the hello and the replayed place were printed");
    let first = printed.lock().unwrap()[0].clone();
    assert!(first.contains("\"type\":\"hello\""), "{first}");

    // A line that is no move is said to the terminal and never sent.
    typed.write_all(b"/fly\n").await.unwrap();
    tokio::time::timeout(Duration::from_secs(5), async {
        while !seen("# no seat command /fly") {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .expect("the terminal was told");

    // While the terminal sits, the table is seated: a second seat is refused unless it takes it.
    let taken = nat20_devkit::seat::seat_url_at(&file(ADMIN), "t1", false)
        .await
        .expect_err("a seated table");
    assert!(taken.contains("--take"), "{taken}");
    assert!(
        nat20_devkit::seat::seat_url_at(&file(ADMIN), "t1", true)
            .await
            .is_ok()
    );

    drop(typed);
    tokio::time::timeout(Duration::from_secs(5), seat)
        .await
        .expect("the seat leaves when the input ends")
        .unwrap()
        .unwrap();
    running.stop.cancel();
}
