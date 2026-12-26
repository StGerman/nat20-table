//! Keeps the Mac awake while a phone's game goes on (CON-101; design
//! `docs/design/iroh-transport-design.md` §3.4): a Mac asleep is the likeliest way a player away
//! from home finds no table. A closed lid still puts it to sleep.

use std::{
    future::Future,
    time::{Duration, Instant},
};

use tokio_util::sync::CancellationToken;

/// How often the tables are looked at.
const LOOK: Duration = Duration::from_secs(20);

/// How long a game nobody is at keeps the Mac awake: a locked phone comes back within it, and a
/// game left for good lets the Mac sleep.
const LEFT: Duration = Duration::from_secs(4 * 60 * 60);

/// Keeps the Mac awake until `stop` while `phones` says a game is on. `phones` gives, for each game
/// a phone has sat down to that is not over, whether a phone is there now.
pub async fn hold<F, Phones>(phones: F, stop: CancellationToken)
where
    F: Fn() -> Phones,
    Phones: Future<Output = Vec<bool>>,
{
    let mut watch = Watch::default();
    let mut held = None;
    loop {
        let wanted = watch.wants(&phones().await, Instant::now());
        if !wanted {
            held = None;
        } else if held.is_none() {
            held = Awake::start();
        }
        tokio::select! {
            () = stop.cancelled() => return,
            () = tokio::time::sleep(LOOK) => {}
        }
    }
}

/// When a phone was last at a game that is still on.
#[derive(Default)]
struct Watch {
    seen: Option<Instant>,
}

impl Watch {
    fn wants(&mut self, phones: &[bool], now: Instant) -> bool {
        if phones.is_empty() {
            self.seen = None;
        } else if phones.contains(&true) || self.seen.is_none() {
            // A phone that came and went between two looks counts as here just now.
            self.seen = Some(now);
        }
        self.seen.is_some_and(|seen| now - seen < LEFT)
    }
}

/// A `caffeinate` process: idle sleep waits while it runs. It ends with this one, or when dropped.
struct Awake(std::process::Child);

impl Awake {
    #[cfg(target_os = "macos")]
    fn start() -> Option<Self> {
        std::process::Command::new("caffeinate")
            .args(["-i", "-w", &std::process::id().to_string()])
            .spawn()
            .ok()
            .map(Self)
    }

    #[cfg(not(target_os = "macos"))]
    fn start() -> Option<Self> {
        None
    }
}

impl Drop for Awake {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_game_keeps_the_mac_awake_until_it_ends_or_is_left_for_good() {
        let start = Instant::now();
        let after = |hours: u64| start + Duration::from_secs(hours * 60 * 60);
        let mut watch = Watch::default();
        assert!(!watch.wants(&[], start), "no game");
        assert!(watch.wants(&[true], after(1)), "a phone is there");
        assert!(watch.wants(&[false], after(4)), "locked for three hours");
        assert!(!watch.wants(&[false], after(6)), "left for five");
        assert!(watch.wants(&[false, true], after(7)), "back again");
        assert!(!watch.wants(&[], after(8)), "the game is over");
        assert!(watch.wants(&[false], after(9)), "came and went unseen");
    }
}
