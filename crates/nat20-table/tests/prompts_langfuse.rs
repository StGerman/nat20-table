//! The prompts against a Langfuse stand-in (CON-51; TS `game/test/prompts.test.ts`): a label
//! loads both prompts, checked; a missing label is a 404 the push treats as new; a push answers
//! its version; every call carries the Basic key.

use std::sync::{Arc, Mutex};

use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    routing::{get, post},
};
use nat20_table::langfuse::LangfuseKeys;
use nat20_table::prompts::{PromptName, PromptSource, Prompts, fetch_prompt, push_prompt};
use serde_json::{Value, json};

#[derive(Default)]
struct Seen {
    pushed: Vec<Value>,
}

type Shared = Arc<Mutex<Seen>>;

const AUTH: &str = "Basic cGs6c2s=";

fn text_of(name: &str) -> &'static str {
    match name {
        "dm" => "# craft\nlook\n# model\nbe brief",
        "clerk" => "# The clerk\nYou ask, they answer.",
        "suggest" => "# suggest\nThree moves.",
        _ => {
            "# rules\nr\n# barbarian\nb\n# bard\nb\n# cleric\nc\n# druid\nd\n# fighter\nf\n# monk\nm\n# paladin\np\n# ranger\nr\n# rogue\nr\n# sorcerer\ns\n# warlock\nw\n# wizard\nw\n# character\n{{name}}\n# team\nt\n# model\nm"
        }
    }
}

async fn fetch(
    Path(name): Path<String>,
    Query(query): Query<std::collections::HashMap<String, String>>,
    headers: HeaderMap,
) -> (StatusCode, Json<Value>) {
    if headers.get("authorization").and_then(|h| h.to_str().ok()) != Some(AUTH) {
        return (StatusCode::UNAUTHORIZED, Json(json!({"message": "no key"})));
    }
    match query.get("label").map(String::as_str) {
        Some("staging") => (
            StatusCode::OK,
            Json(json!({"type": "text", "name": name, "prompt": text_of(&name), "version": 4})),
        ),
        Some("chat") => (
            StatusCode::OK,
            Json(json!({"type": "chat", "prompt": [], "version": 1})),
        ),
        _ => (StatusCode::NOT_FOUND, Json(json!({"message": "not found"}))),
    }
}

async fn push(
    State(seen): State<Shared>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> (StatusCode, Json<Value>) {
    assert_eq!(headers.get("authorization").unwrap(), AUTH);
    seen.lock().unwrap().pushed.push(body);
    (StatusCode::CREATED, Json(json!({"version": 9})))
}

async fn langfuse() -> (String, Shared) {
    let seen: Shared = Arc::default();
    let app = Router::new()
        .route("/api/public/v2/prompts/{name}", get(fetch))
        .route("/api/public/v2/prompts", post(push))
        .with_state(Arc::clone(&seen));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    (format!("http://{addr}/"), seen)
}

fn keys(base_url: String) -> LangfuseKeys {
    LangfuseKeys {
        public_key: "pk".into(),
        secret_key: "sk".into(),
        base_url,
    }
}

#[tokio::test]
async fn a_label_loads_pushes_and_refuses_as_the_ts_table_does() {
    let (url, seen) = langfuse().await;
    let keys = keys(url);
    let client = nat20_table::http::builder().no_proxy().build().unwrap();
    let dir = std::path::Path::new("/nowhere");

    let prompts = Prompts::load(
        &PromptSource::Langfuse("staging".into()),
        Some(&keys),
        &client,
        dir,
    )
    .await
    .unwrap();
    assert_eq!(
        prompts.line(),
        "prompts: dm v4 @staging, player v4 @staging, clerk v4 @staging, suggest v4 @staging"
    );
    assert_eq!(
        prompts
            .part(PromptName::Player, "character", &[("name", "Ilsa")])
            .unwrap(),
        "Ilsa"
    );
    assert_eq!(prompts.link(Some("dm")), Some(("dm", 4)));

    let missing = fetch_prompt(&client, PromptName::Dm, "production", &keys)
        .await
        .unwrap_err();
    assert_eq!(missing.status, Some(404));
    assert!(
        missing
            .message
            .starts_with("Langfuse prompt dm@production: HTTP 404")
    );
    let chat = fetch_prompt(&client, PromptName::Dm, "chat", &keys)
        .await
        .unwrap_err();
    assert_eq!(chat.message, "Langfuse prompt dm@chat is not a text prompt");
    let unkeyed = LangfuseKeys {
        secret_key: "wrong".into(),
        ..keys.clone()
    };
    assert_eq!(
        fetch_prompt(&client, PromptName::Dm, "staging", &unkeyed)
            .await
            .unwrap_err()
            .status,
        Some(401)
    );
    // No keys for a label: the run stops before play.
    let err = Prompts::load(
        &PromptSource::Langfuse("staging".into()),
        None,
        &client,
        dir,
    )
    .await
    .unwrap_err();
    assert_eq!(err, "PROMPTS=langfuse:staging needs the LANGFUSE_* keys");

    let labels = vec!["staging".to_string(), "production".to_string()];
    let version = push_prompt(&client, PromptName::Dm, "# model\nnew", &labels, &keys)
        .await
        .unwrap();
    assert_eq!(version, 9);
    let pushed = &seen.lock().unwrap().pushed[0];
    assert_eq!(pushed["name"], "dm");
    assert_eq!(pushed["type"], "text");
    assert_eq!(pushed["prompt"], "# model\nnew");
    assert_eq!(pushed["labels"], json!(["staging", "production"]));
}
