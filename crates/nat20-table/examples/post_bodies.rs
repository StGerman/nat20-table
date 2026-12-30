//! Scratch, never merged: posts each body of a JSON-lines file with the ChatGPT sign-in and writes
//! what came back, one line each.
use std::io::Write;
use std::path::Path;
use std::time::Instant;

use nat20_runtime::{CallItem, Transport};
use nat20_table::responses::DirectTransport;
use serde_json::{Value, json};
use tokio_util::sync::CancellationToken;

#[tokio::main]
async fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().collect();
    let token = std::env::var("NAT20_CHATGPT_TOKEN_FILE").map_err(|e| e.to_string())?;
    let transport = DirectTransport::new(Path::new(&token))?;
    let bodies = std::fs::read_to_string(&args[1]).map_err(|e| e.to_string())?;
    let mut out = std::fs::File::create(&args[2]).map_err(|e| e.to_string())?;
    for line in bodies.lines() {
        let row: Value = serde_json::from_str(line).map_err(|e| e.to_string())?;
        let since = Instant::now();
        let mut call = transport.post(&row["body"], CancellationToken::new());
        let (mut done, mut text, mut first) = (Value::Null, String::new(), None);
        while let Some(item) = call.items.recv().await {
            let CallItem::Data(data) = item else { continue };
            let Ok(event) = serde_json::from_str::<Value>(&data) else { continue };
            match event["type"].as_str() {
                Some("response.output_text.delta") => {
                    first.get_or_insert(since.elapsed().as_millis() as u64);
                    text.push_str(event["delta"].as_str().unwrap_or_default());
                }
                Some("response.completed") => done = event["response"]["usage"].clone(),
                _ => {}
            }
        }
        let end = call.done.await.map_err(|e| e.to_string())?;
        let said = json!({
            "name": row["name"], "status": end.status, "code": end.code, "message": end.message,
            "usage": done, "first_ms": first, "ms": since.elapsed().as_millis() as u64, "text": text,
        });
        writeln!(out, "{said}").map_err(|e| e.to_string())?;
        println!("{} {} in {} cached {} written {}", row["name"], end.status, done["input_tokens"],
            done["input_tokens_details"]["cached_tokens"], done["input_tokens_details"]["cache_write_tokens"]);
        if end.status == 401 || end.status == 429 {
            return Err(format!("stopped: {:?}", end.code));
        }
    }
    Ok(())
}
