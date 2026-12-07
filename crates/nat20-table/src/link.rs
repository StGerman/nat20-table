//! The link the Fine Print app takes (nat20-app `TableLink`, TS `tableLink` in
//! `game/src/play/listener.ts`): where the table is, the seat's token, the relay's when the phone
//! carries the model calls, and the table's id on a server that holds many. The server builds it;
//! everything else only prints or draws it (design §6).

use std::net::{IpAddr, Ipv4Addr, UdpSocket};

/// `fineprint://table?host=…&port=…&token=…[&relay=…]&table=…`. Every value is a host name, an
/// address, a number or hex, so none needs escaping.
pub fn table_link(host: &str, port: u16, token: &str, relay: Option<&str>, table: &str) -> String {
    let relay = relay.map(|r| format!("&relay={r}")).unwrap_or_default();
    format!("fineprint://table?host={host}&port={port}&token={token}{relay}&table={table}")
}

/// This machine's address on the network its default route uses, for the link a phone on that
/// network connects with; `127.0.0.1` when there is none. Connecting a UDP socket sends nothing.
pub fn lan_address() -> IpAddr {
    let local = IpAddr::V4(Ipv4Addr::LOCALHOST);
    UdpSocket::bind("0.0.0.0:0")
        .and_then(|socket| {
            socket.connect("192.0.2.1:9")?;
            socket.local_addr()
        })
        .map(|address| address.ip())
        .ok()
        .filter(|ip| !ip.is_unspecified())
        .unwrap_or(local)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_link_names_the_table() {
        assert_eq!(
            table_link("192.168.1.5", 7020, "ab12", None, "t1"),
            "fineprint://table?host=192.168.1.5&port=7020&token=ab12&table=t1"
        );
        assert_eq!(
            table_link("mac.local", 1, "ab", Some("cd"), "t2"),
            "fineprint://table?host=mac.local&port=1&token=ab&relay=cd&table=t2"
        );
    }
}
