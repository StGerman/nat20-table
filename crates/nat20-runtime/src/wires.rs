//! The wires' versions and hashes, made from `nat20-seat-contract` by `xtask gen` into
//! `generated/nat20-seat.wires.json` (CON-48). The TS table says the same pair, read from the same
//! file, and the app is built against it (`contract/seat/goldens/wire.json`, `ci/pull-goldens.sh`).

use std::sync::LazyLock;

use serde::Deserialize;

/// A wire's version and hash.
#[derive(Debug, Clone, Deserialize)]
pub struct WireId {
    /// The version.
    pub version: u32,
    /// The sha256, 64 hex digits.
    pub hash: String,
}

#[derive(Deserialize)]
struct Wires {
    seat: WireId,
    relay: WireId,
    agent: WireId,
    cloud: String,
}

static WIRES: LazyLock<Wires> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../../generated/nat20-seat.wires.json"))
        .expect("generated/nat20-seat.wires.json holds the wires")
});

/// The seat wire this server speaks.
pub fn seat() -> WireId {
    WIRES.seat.clone()
}

/// The relay wire this server speaks.
pub fn relay() -> WireId {
    WIRES.relay.clone()
}

/// The agent wire this server speaks (CON-96).
pub fn agent() -> WireId {
    WIRES.agent.clone()
}

/// The three as one: an app and a table of the cloud that say the same can talk (CON-167).
pub fn cloud() -> &'static str {
    &WIRES.cloud
}
