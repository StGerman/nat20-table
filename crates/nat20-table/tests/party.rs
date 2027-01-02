//! A live game's saved party at the server (API-45): a party the engine refuses is refused before
//! the table opens, and one party plays at one table at a time.

use std::path::Path;
use std::time::Duration;

use nat20_table::{art::ArtRoots, server};
use serde_json::{Value, json};

const ADMIN: &str = "admin-token";

fn client() -> reqwest::Client {
    nat20_table::http::builder().no_proxy().build().unwrap()
}

/// A checkout of its own: every top-level entry of this one linked in, with its own `rosters/`
/// and `runs/`, so nothing is written into the build's checkout.
fn checkout(name: &str) -> std::path::PathBuf {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let root = std::env::temp_dir().join(format!("nat20-party-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("rosters")).unwrap();
    for entry in std::fs::read_dir(&repo).unwrap() {
        let entry = entry.unwrap();
        let file = entry.file_name();
        if file == "rosters" || file == "runs" || file == "target" {
            continue;
        }
        std::os::unix::fs::symlink(
            std::fs::canonicalize(entry.path()).unwrap(),
            root.join(&file),
        )
        .unwrap();
    }
    root
}

async fn post(port: u16, source: Value) -> (u16, Value) {
    let reply = client()
        .post(format!("http://127.0.0.1:{port}/admin/tables"))
        .bearer_auth(ADMIN)
        .json(&json!({ "source": source }))
        .send()
        .await
        .unwrap();
    let status = reply.status().as_u16();
    (status, reply.json().await.unwrap())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_party_is_checked_before_its_table_opens_and_plays_at_one_table() {
    let root = checkout("server");
    let running = server::start(server::ServerConfig {
        bind: [127, 0, 0, 1].into(),
        port: 0,
        link_host: "127.0.0.1".into(),
        admin_token: ADMIN.into(),
        art: ArtRoots::of_studio(&nat20_table::pack::studio_of(&root)),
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

    // A party the engine can't start (a pregen this build lacks) is refused, no table opened.
    let bad = json!({
        "format": 2,
        "characters": [{"handle": "bren", "pregen": "no_such_pregen", "level": 2, "xp": 0,
                        "equipment": [], "purse": {}}],
    });
    std::fs::write(root.join("rosters/bad.json"), bad.to_string()).unwrap();
    let (status, body) = post(
        port,
        json!({"kind": "adventure", "adventure": "the_silent_mill", "party": {"roster": "bad"}}),
    )
    .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["code"], "bad_adventure");
    let message = body["message"].as_str().unwrap();
    assert!(
        message.starts_with("bad: ") && message.contains("no_such_pregen"),
        "{message}"
    );

    // One table plays a party; a second is refused until the first has ended.
    let mill = json!({"kind": "adventure", "adventure": "the_silent_mill",
                      "party": {"roster": "crew", "start": "new"}});
    let (status, first) = post(port, mill.clone()).await;
    assert_eq!(status, 201, "{first}");
    let (status, body) = post(port, mill.clone()).await;
    assert_eq!(status, 422, "{body}");
    assert!(
        body["message"]
            .as_str()
            .unwrap()
            .contains("another table is playing this party"),
        "{body}"
    );
    let id = first["table"]["id"].as_str().unwrap();
    client()
        .delete(format!("http://127.0.0.1:{port}/admin/tables/{id}"))
        .bearer_auth(ADMIN)
        .send()
        .await
        .unwrap();
    let reopened = tokio::time::timeout(Duration::from_secs(60), async {
        loop {
            let (status, body) = post(port, mill.clone()).await;
            if status == 201 {
                return body;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    })
    .await
    .expect("the party is free once its table's game ends");
    assert_eq!(reopened["table"]["kind"], "adventure");
    running.stop.cancel();
    running.done.await.unwrap().unwrap();
    let _ = std::fs::remove_dir_all(&root);
}
