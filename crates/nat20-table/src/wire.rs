//! The two wires' hashes. Until CON-48 makes the seat wire's hash from `nat20-seat-contract`, the
//! TS table owns both hashes and writes them to `game/test/goldens/wire.json`, which the app is
//! built against (`ci/pull-goldens.sh`) and `npm run screens:check` keeps fresh. The Rust server
//! says the same pair, so a phone built for today's table sits at this one too.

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
struct Goldens {
    version: u32,
    hash: String,
    relay: WireId,
}

static GOLDENS: LazyLock<Goldens> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../../game/test/goldens/wire.json"))
        .expect("game/test/goldens/wire.json holds both wires")
});

/// The seat wire this server speaks.
pub fn seat() -> WireId {
    WireId {
        version: GOLDENS.version,
        hash: GOLDENS.hash.clone(),
    }
}

/// The relay wire this server speaks.
pub fn relay() -> WireId {
    GOLDENS.relay.clone()
}
