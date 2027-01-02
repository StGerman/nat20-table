//! `GET /table/{id}/art/<path>` against a running server (CON-49; TS `seat-wire/art.ts`): the seat
//! token in a header, never in the URL; only art the seat's events have named; the same 404 for a
//! guessed name as for a missing file; an ETag the next request can send back.

use std::{path::Path, time::Duration};

use futures_util::StreamExt;
use nat20_table::{art::ArtRoots, server};
use reqwest::{Client, Response, StatusCode, header};
use serde_json::Value;
use tokio_tungstenite::tungstenite::Message;

const ADMIN: &str = "0123456789abcdef0123456789abcdef";
const PICTURE: &str = "places/wend/green.jpg";

fn client() -> Client {
    nat20_table::http::builder().no_proxy().build().unwrap()
}

async fn fetch(url: String, token: &str) -> Response {
    let request = client().get(url).bearer_auth(token);
    request.send().await.unwrap()
}

/// Opens a table on the tape that shows the place, and returns its seat's token.
async fn open_table(port: u16) -> String {
    let tape = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../contract/seat/goldens/place-pictures-ru.tape.jsonl");
    let opened: Value = client()
        .post(format!("http://127.0.0.1:{port}/admin/tables"))
        .bearer_auth(ADMIN)
        .json(&serde_json::json!({"source": {"kind": "replay", "tape": tape, "pace_ms": 0}}))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let link = opened["link"].as_str().unwrap();
    link.split("token=")
        .nth(1)
        .unwrap()
        .split('&')
        .next()
        .unwrap()
        .to_owned()
}

/// Sits at the table until the seat is shown the place's picture.
async fn shown(port: u16, token: &str) {
    let url = format!("ws://127.0.0.1:{port}/table/t1/seat?token={token}");
    let (mut window, _) = tokio_tungstenite::connect_async(&url).await.unwrap();
    loop {
        let frame = tokio::time::timeout(Duration::from_secs(5), window.next())
            .await
            .expect("the place was never shown")
            .unwrap()
            .unwrap();
        if let Message::Text(text) = frame
            && text.contains(PICTURE)
        {
            break;
        }
    }
}

#[tokio::test]
async fn the_seat_fetches_only_what_it_was_shown_and_only_with_its_token() {
    let root = std::env::temp_dir().join(format!("nat20-art-{}", std::process::id()));
    let pictures = root.join("worlds/wend/places/pictures");
    std::fs::create_dir_all(&pictures).unwrap();
    std::fs::write(pictures.join("green.jpg"), b"a green").unwrap();
    std::fs::write(pictures.join("cellar.jpg"), b"a cellar").unwrap();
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
    let token = open_table(port).await;
    let art = |path: &str| format!("http://127.0.0.1:{port}/table/t1/art/{path}");

    // Before the seat was shown the place, its picture is as missing as a guessed one.
    let early = fetch(art(PICTURE), &token).await;
    assert_eq!(early.status(), StatusCode::NOT_FOUND);

    shown(port, &token).await;

    let ok = fetch(art(PICTURE), &token).await;
    assert_eq!(ok.status(), StatusCode::OK);
    assert_eq!(ok.headers()[header::CONTENT_TYPE], "image/jpeg");
    assert_eq!(ok.headers()[header::CACHE_CONTROL], "private, no-cache");
    let etag = ok.headers()[header::ETAG].to_str().unwrap().to_owned();
    assert_eq!(ok.bytes().await.unwrap().as_ref(), b"a green");

    let again = client()
        .get(art(PICTURE))
        .bearer_auth(&token)
        .header(header::IF_NONE_MATCH, &etag)
        .send()
        .await
        .unwrap();
    assert_eq!(again.status(), StatusCode::NOT_MODIFIED);

    let head = client()
        .head(art(PICTURE))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap();
    assert_eq!(head.status(), StatusCode::OK);
    assert_eq!(head.bytes().await.unwrap().len(), 0);

    // A picture on disk that the seat was never told of, a path of no kind, a wrong token, no
    // token, another table, and the token in the address.
    for (path, auth, status) in [
        (
            "places/wend/cellar.jpg",
            Some(token.as_str()),
            StatusCode::NOT_FOUND,
        ),
        (
            "places/wend/%2E%2E/green.jpg",
            Some(token.as_str()),
            StatusCode::NOT_FOUND,
        ),
        (PICTURE, Some("0000"), StatusCode::UNAUTHORIZED),
        (PICTURE, None, StatusCode::UNAUTHORIZED),
    ] {
        let mut request = client().get(art(path));
        if let Some(auth) = auth {
            request = request.bearer_auth(auth);
        }
        assert_eq!(
            request.send().await.unwrap().status(),
            status,
            "{path} {auth:?}"
        );
    }
    let other = fetch(
        format!("http://127.0.0.1:{port}/table/t2/art/{PICTURE}"),
        &token,
    )
    .await;
    assert_eq!(other.status(), StatusCode::UNAUTHORIZED);
    let in_url = fetch(format!("{}?token={token}", art(PICTURE)), &token).await;
    assert_eq!(in_url.status(), StatusCode::BAD_REQUEST);
    // In the path too, with no header at all: refused before anything is looked up or logged.
    let in_path = client()
        .get(art(&format!("portraits/{token}.jpg")))
        .send()
        .await
        .unwrap();
    assert_eq!(in_path.status(), StatusCode::BAD_REQUEST);

    running.stop.cancel();
    running.done.await.unwrap().unwrap();
    std::fs::remove_dir_all(&root).unwrap();
}
