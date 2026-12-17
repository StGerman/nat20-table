//! The phone side from a terminal (a second Mac, or this one): `phone <endpoint id> [art file]`;
//! `IROH_SPIKE_RELAY_ONLY=1` forces the relay path.

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let id = std::env::args().nth(1).expect("endpoint id");
    let art = std::env::args().nth(2);
    let relay_only = std::env::var_os("IROH_SPIKE_RELAY_ONLY").is_some();
    let endpoint = iroh_spike::bind_client(relay_only).await?;
    let (client, report) = iroh_spike::connect(endpoint, &id, 10.0).await?;
    println!("connect {report}");
    println!("ping {}", client.ping(50).await?);
    if let Some(name) = art {
        println!("fetch {}", client.fetch(&name).await?);
    }
    client.close().await;
    Ok(())
}
