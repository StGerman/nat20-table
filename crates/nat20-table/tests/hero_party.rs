//! CON-155 (prologue party design H2): a made hero plays their own saved party, kept in the
//! hero's folder with the table's record beside it. A hero with none plays as before and saves
//! nothing; one table at a time plays the party; a dead hero is refused. No model: no phone
//! comes to these tables.
//!
//! One test in its own binary: it points `NAT20_CHARACTERS_DIR` at a temporary folder.

use std::path::{Path, PathBuf};
use std::time::Duration;

use nat20_api_server::{Server, template};
use nat20_table::hero_party::{self, Record};
use nat20_table::made_hero::{self, Header};
use nat20_table::{art::ArtRoots, live, roster, server};
use serde_json::{Value, json};

const ADMIN: &str = "admin-token";
const MILL: &str = "the_silent_mill";

fn client() -> reqwest::Client {
    nat20_table::http::builder().no_proxy().build().unwrap()
}

/// A checkout of its own: every top-level entry of this one linked in, with its own `runs/`.
fn checkout(name: &str) -> PathBuf {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let root = std::env::temp_dir().join(format!("nat20-hero-party-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    for entry in std::fs::read_dir(&repo).unwrap() {
        let entry = entry.unwrap();
        let file = entry.file_name();
        if file == "rosters" || file == "runs" || file == "target" {
            continue;
        }
        let linked = std::fs::canonicalize(entry.path()).unwrap();
        std::os::unix::fs::symlink(linked, root.join(&file)).unwrap();
    }
    root
}

async fn post(port: u16, source: &Value) -> (u16, Value) {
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

async fn close(port: u16, table: &Value) {
    let id = table["table"]["id"].as_str().unwrap();
    client()
        .delete(format!("http://127.0.0.1:{port}/admin/tables/{id}"))
        .bearer_auth(ADMIN)
        .send()
        .await
        .unwrap();
}

/// Ann's party as the engine saves it once the Mill's first scene has stood her in her seat.
fn party_of(cast: &live::Cast) -> nat20_api_contract::Roster {
    let mut server = Server::with_data_dir(cast.dir.clone());
    let mut n = 0;
    let mut call = |mut request: Value| -> Value {
        n += 1;
        request["v"] = json!(1);
        request["id"] = json!(format!("h-{n}"));
        request["viewer"] = json!("dm");
        let response: Value =
            serde_json::from_str(&server.handle_line(&request.to_string())).unwrap();
        assert_eq!(response["ok"], true, "{request}: {response}");
        response
    };
    let first = cast.pack.adventure.scenes[0].id.clone();
    call(json!({ "cmd": "new_session" }));
    call(json!({ "cmd": "load_scene", "scene_id": first, "cast": cast.seats }));
    let saved = call(json!({ "cmd": "save_roster" }));
    serde_json::from_value(saved["result"]["roster"].clone()).unwrap()
}

/// A dead hero's story is closed: no table opens.
async fn a_dead_hero_is_refused(port: u16, own: &Path, mill: &Value) {
    let dead = Record {
        pack: MILL.into(),
        ended: true,
        dead: true,
        ..Record::default()
    };
    tokio::time::timeout(Duration::from_secs(60), async {
        loop {
            hero_party::write(own, &dead).unwrap();
            let (status, body) = post(port, mill).await;
            if status == 422 && body["message"].as_str().unwrap().starts_with("Ann is dead") {
                return;
            }
            // The table closed above may still write its own record over this one.
            if status == 201 {
                close(port, &body).await;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    })
    .await
    .expect("a dead hero is refused");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_made_hero_plays_their_own_saved_party() {
    let made = std::env::temp_dir().join(format!("hero-party-made-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&made);
    // SAFETY: the only test in this binary, so no other thread reads the environment.
    unsafe { std::env::set_var(nat20_api_server::paths::CHARACTERS_DIR_VAR, &made) };

    let species = template::read_species().unwrap();
    let human = species.species.iter();
    let human = human
        .clone()
        .find(|s| s.species == "nat20_core::species.human");
    let wizard = template::read("wizard").unwrap();
    let build = template::compose(&wizard, human.unwrap(), None, "ann", "Ann").unwrap();
    let header = Header {
        name: "Ann".into(),
        pronouns: "she/her".into(),
        look: "Human. Tall, and thin as a mast.".into(),
        oath: None,
    };
    made_hero::save(&template::at_level_two(&wizard, &build), &header).unwrap();
    let own = hero_party::dir("ann");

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
    let mill = json!({"kind": "adventure", "adventure": MILL, "hero": "ann"});

    // A hero with no party plays the Mill as before: nothing of theirs is taken or written.
    let (status, first) = post(port, &mill).await;
    assert_eq!(status, 201, "{first}");
    let (status, second) = post(port, &mill).await;
    assert_eq!(status, 201, "{second}");
    close(port, &first).await;
    close(port, &second).await;
    assert_eq!(hero_party::read(&own), Ok(None));
    assert!(!own.join("party.json").exists());

    // With a party saved by an earlier pack, the Mill plays it: one table at a time.
    let cast = live::cast_hero(&root, MILL, "ann").expect("the cast");
    roster::write_roster(&own, hero_party::PARTY, &party_of(&cast), "earlier").unwrap();
    let earlier = Record {
        pack: "the_first_hour".into(),
        ended: true,
        ..Record::default()
    };
    hero_party::write(&own, &earlier).unwrap();
    let (status, table) = post(port, &mill).await;
    assert_eq!(status, 201, "{table}");
    let begun = hero_party::read(&own).unwrap().expect("the record");
    assert_eq!(
        (begun.pack.as_str(), begun.ended, begun.dead),
        (MILL, false, false)
    );
    // The hero's seat is written with it: the roster's entry there says a death too.
    assert_eq!(Some(&begun.seat), cast.human.as_ref().map(|h| &h.0));
    let (status, body) = post(port, &mill).await;
    assert_eq!(status, 422, "{body}");
    let why = body["message"].as_str().unwrap();
    assert!(why.contains("another table is playing this party"), "{why}");
    close(port, &table).await;
    let again = tokio::time::timeout(Duration::from_secs(60), async {
        loop {
            let (status, body) = post(port, &mill).await;
            if status == 201 {
                return body;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    })
    .await
    .expect("the party is free once its table's game ends");
    close(port, &again).await;

    a_dead_hero_is_refused(port, &own, &mill).await;

    running.stop.cancel();
    running.done.await.unwrap().unwrap();
    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&made);
}
