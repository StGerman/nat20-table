//! A host's addresses, asked of the device itself (CON-102).
//!
//! iroh asks name servers on its own: first the one the device names, and the public ones only after
//! that one has been silent for 6 s. It gives a whole lookup 3 s, so where the first is silent the
//! public ones are never asked and the relay stays "not found": so it was on an iPhone on 5G on
//! 2027-01-02. The device's own lookup is what other apps use, and it follows the network the phone
//! is on.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use futures_util::future::BoxFuture;
use iroh::dns::{BoxIter, DnsError, DnsResolver, Resolver, TxtRecordData};
use n0_error::{AnyError, e};

/// The device's own lookup, for an endpoint on a phone.
pub(crate) fn of_the_device() -> DnsResolver {
    DnsResolver::custom(DeviceNames)
}

/// It keeps nothing: the device remembers the answers and drops them when its network changes.
#[derive(Debug, Clone, Copy)]
struct DeviceNames;

/// The addresses of `host` that `pick` takes.
async fn addresses<A: Send + 'static>(
    host: String,
    pick: fn(IpAddr) -> Option<A>,
) -> Result<BoxIter<A>, DnsError> {
    let found = tokio::net::lookup_host((host, 0)).await;
    let found = found.map_err(|e| DnsError::from(AnyError::from_std(e)))?;
    let of_this_kind: Vec<A> = found.filter_map(|at| pick(at.ip())).collect();
    if of_this_kind.is_empty() {
        return Err(e!(DnsError::NoResponse));
    }
    Ok(Box::new(of_this_kind.into_iter()))
}

impl Resolver for DeviceNames {
    fn lookup_ipv4(&self, host: String) -> BoxFuture<'static, Result<BoxIter<Ipv4Addr>, DnsError>> {
        Box::pin(addresses(host, |ip| match ip {
            IpAddr::V4(ip) => Some(ip),
            IpAddr::V6(_) => None,
        }))
    }

    fn lookup_ipv6(&self, host: String) -> BoxFuture<'static, Result<BoxIter<Ipv6Addr>, DnsError>> {
        Box::pin(addresses(host, |ip| match ip {
            IpAddr::V6(ip) => Some(ip),
            IpAddr::V4(_) => None,
        }))
    }

    /// The device answers for addresses only. Nothing asks: a table is found through the relay its
    /// link names, never by a record of its key.
    fn lookup_txt(
        &self,
        _: String,
    ) -> BoxFuture<'static, Result<BoxIter<TxtRecordData>, DnsError>> {
        Box::pin(async { Err(e!(DnsError::NoResponse)) })
    }

    fn clear_cache(&self) {}

    fn reset(&self) -> Box<dyn Resolver> {
        Box::new(*self)
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    const WAIT: Duration = Duration::from_secs(5);

    #[tokio::test]
    async fn the_device_finds_a_hosts_addresses() {
        let found = of_the_device().lookup_ipv4_ipv6("localhost", WAIT).await;
        let found: Vec<IpAddr> = found.unwrap().collect();
        assert!(
            found.contains(&IpAddr::V4(Ipv4Addr::LOCALHOST)),
            "{found:?}"
        );
    }

    /// RFC 6761: no name under `.invalid` has an address.
    #[tokio::test]
    async fn a_name_without_an_address_is_an_error() {
        let found = of_the_device().lookup_ipv4("table.invalid", WAIT).await;
        assert!(found.is_err());
    }
}
