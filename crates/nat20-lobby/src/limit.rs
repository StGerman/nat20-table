//! How often one address may ask (design `cloud-deploy-design.md` §2.2): a window of a minute, in
//! memory. It stops a script from filling the disk with nonces, and no player meets it.

use std::{collections::HashMap, net::IpAddr, sync::Mutex};

/// Requests one address may make in a minute.
const A_MINUTE: u32 = 60;

/// Counts requests by address, for the minute that runs.
#[derive(Default)]
pub struct Limit(Mutex<(i64, HashMap<IpAddr, u32>)>);

impl Limit {
    /// Counts a request of `from` at `now`, in seconds; false when it is one too many.
    pub fn lets(&self, from: IpAddr, now: i64) -> bool {
        let mut counted = self.0.lock().expect("limit lock");
        let minute = now / 60;
        if counted.0 != minute {
            *counted = (minute, HashMap::new());
        }
        let asked = counted.1.entry(from).or_default();
        *asked += 1;
        *asked <= A_MINUTE
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_address_waits_for_the_next_minute_and_keeps_nobody_else() {
        let limit = Limit::default();
        let (one, other) = ([10, 0, 0, 1].into(), [10, 0, 0, 2].into());
        assert!((0..A_MINUTE).all(|_| limit.lets(one, 600)));
        assert!(!limit.lets(one, 659));
        assert!(limit.lets(other, 659));
        assert!(limit.lets(one, 660));
    }
}
