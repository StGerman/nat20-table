//! The link the Fine Print app takes (nat20-app `TableLink`, TS `tableLink` in
//! `game/src/play/listener.ts`): where the table is, the seat's token, the relay's when the phone
//! carries the model calls, and the table's id on a server that holds many. The server builds it;
//! everything else only prints or draws it (design §6).

use std::net::{IpAddr, Ipv4Addr, UdpSocket};

use crate::remote::Dial;

/// Where a table is and the tokens to sit at it.
#[derive(Debug, Clone, Copy)]
pub struct TableLink<'a> {
    /// The host on the home network, and the port there: TCP, and UDP when `dial` is there.
    pub host: &'a str,
    /// The port.
    pub port: u16,
    /// The seat's token.
    pub token: &'a str,
    /// The relay wire's token, when the phone makes the model calls.
    pub relay: Option<&'a str>,
    /// The table's id on this server.
    pub table: &'a str,
    /// How a phone off the home network reaches the server (CON-101), when it can.
    pub dial: Option<&'a Dial>,
}

impl std::fmt::Display for TableLink<'_> {
    /// `fineprint://table?host=…&port=…&token=…[&relay=…]&table=…[&peer=…&via=…&pass=…]`. `via` and
    /// `pass` are escaped; every other value is a host name, an address, a number or hex.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Self {
            host, port, token, ..
        } = self;
        write!(f, "fineprint://table?host={host}&port={port}&token={token}")?;
        if let Some(relay) = self.relay {
            write!(f, "&relay={relay}")?;
        }
        write!(f, "&table={}", self.table)?;
        if let Some(Dial { peer, via, pass }) = self.dial {
            let escaped = form_urlencoded::Serializer::new(String::new())
                .append_pair("via", via.as_str())
                .append_pair("pass", pass)
                .finish();
            write!(f, "&peer={peer}&{escaped}")?;
        }
        Ok(())
    }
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

    const HOME: TableLink = TableLink {
        host: "192.168.1.5",
        port: 7020,
        token: "ab12",
        relay: None,
        table: "t1",
        dial: None,
    };

    #[test]
    fn the_link_names_the_table() {
        assert_eq!(
            HOME.to_string(),
            "fineprint://table?host=192.168.1.5&port=7020&token=ab12&table=t1"
        );
        let called = TableLink {
            relay: Some("cd"),
            table: "t2",
            ..HOME
        };
        assert_eq!(
            called.to_string(),
            "fineprint://table?host=192.168.1.5&port=7020&token=ab12&relay=cd&table=t2"
        );
    }

    #[test]
    fn a_link_from_anywhere_names_the_key_and_the_relay() {
        let key = iroh::SecretKey::from_bytes(&[7; 32]);
        let dial = Dial {
            peer: key.public(),
            via: crate::remote::RELAY.parse().unwrap(),
            pass: "ef&1".into(),
        };
        let link = TableLink {
            dial: Some(&dial),
            ..HOME
        };
        assert_eq!(
            link.to_string(),
            format!(
                "{HOME}&peer={}&via=https%3A%2F%2Fnat20-relay.fly.dev%2F&pass=ef%261",
                key.public()
            )
        );
    }
}
