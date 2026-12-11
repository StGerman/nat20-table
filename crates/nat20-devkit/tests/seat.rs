//! `nat20-dev seat` at a replay table of a running server: it prints the table's `hello` and the
//! replayed events raw; a line that is no move stays in the terminal; the seat leaves when the
//! input ends.

use std::{
    path::Path,
    sync::{Arc, Mutex},
    time::Duration,
};

use nat20_table::{art::ArtRoots, server};
use serde_json::Value;
use tokio::io::{AsyncWriteExt, BufReader};

const ADMIN: &str = "0123456789abcdef0123456789abcdef";

#[tokio::test]
async fn the_terminal_seat_prints_the_table_raw() {
    let root = std::env::temp_dir().join(format!("nat20-devkit-seat-{}", std::process::id()));
    std::fs::create_dir_all(&root).unwrap();
    let running = server::start(server::ServerConfig {
        bind: [127, 0, 0, 1].into(),
        port: 0,
        link_host: "127.0.0.1".into(),
        admin_token: ADMIN.into(),
        art: ArtRoots::of_repo(&root),
        repo: root.clone(),
        runs: root.join("runs"),
        token_file: None,
    })
    .await
    .unwrap();
    let port = running.addr.port();
    let tape = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../game/test/goldens/place-pictures-ru.tape.jsonl");
    let opened: Value = nat20_table::http::builder()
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
    let token = opened["link"]
        .as_str()
        .unwrap()
        .split("token=")
        .nth(1)
        .unwrap()
        .split('&')
        .next()
        .unwrap()
        .to_owned();
    let url = format!("ws://127.0.0.1:{port}/table/t1/seat?token={token}");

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

    drop(typed);
    tokio::time::timeout(Duration::from_secs(5), seat)
        .await
        .expect("the seat leaves when the input ends")
        .unwrap()
        .unwrap();
    let _ = std::fs::remove_dir_all(&root);
}
