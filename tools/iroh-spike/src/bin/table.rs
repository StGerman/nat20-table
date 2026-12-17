//! The table side: `cargo run --release --bin table -- <art folder>`. Keeps its key in
//! `~/.nat20/iroh-spike.key` so the id survives a restart.

use std::path::PathBuf;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let art = PathBuf::from(std::env::args().nth(1).unwrap_or_else(|| ".".into()));
    let home = PathBuf::from(std::env::var("HOME")?);
    let key = iroh_spike::load_or_make_key(&home.join(".nat20/iroh-spike.key"))?;
    println!("serving art from {}", art.display());
    iroh_spike::serve(key, art).await
}
