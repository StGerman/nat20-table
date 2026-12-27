//! The link the Fine Print app takes (nat20-app `TableLink`, TS `tableLink` in
//! `game/src/play/listener.ts`): where the table is, the seat's token, the relay's when the phone
//! carries the model calls, and the table's id on a server that holds many. The server builds it;
//! everything else only prints or draws it (design §6).

use std::{
    collections::HashMap,
    net::{IpAddr, Ipv4Addr, UdpSocket},
};

use data_encoding::{BASE32_NOPAD, HEXLOWER};

use crate::remote::{Dial, RELAY};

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

/// The link in the letters a QR code packs tightest (nat20-app `TableCode.swift` reads it): a link that
/// works from any network makes a code too fine for a phone to read from a screen otherwise.
///
/// `FINEPRINT://T/<host>:<port>/<TABLE>/<token>/<relay or ->[/<peer>/<pass>]`, the tokens and the key in
/// Base32 of their bytes. `via` is our relay and is left out. A link these letters can't say comes back
/// as it is.
pub fn code(link: &str) -> String {
    short(link).unwrap_or_else(|| link.to_owned())
}

fn short(link: &str) -> Option<String> {
    let (_, query) = link.split_once('?')?;
    let said: HashMap<_, _> = form_urlencoded::parse(query.as_bytes()).collect();
    let packed = |name: &str| {
        let bytes = HEXLOWER.decode(said.get(name)?.as_bytes()).ok()?;
        Some(BASE32_NOPAD.encode(&bytes))
    };
    let (host, port, table) = (said.get("host")?, said.get("port")?, said.get("table")?);
    // The capitals have to say the same name, and a QR code's have no underscore.
    if host.contains(char::is_uppercase) || table.contains('_') {
        return None;
    }
    let mut parts = vec![
        format!("{host}:{port}"),
        table.to_string(),
        packed("token")?,
    ];
    parts.push(match said.get("relay") {
        Some(_) => packed("relay")?,
        None => "-".to_owned(),
    });
    if let Some(via) = said.get("via") {
        if via != RELAY {
            return None;
        }
        parts.extend([packed("peer")?, packed("pass")?]);
    }
    Some(format!("FINEPRINT://T/{}", parts.join("/")).to_uppercase())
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

    const ROAD: &str = "fineprint://table?host=192.168.100.180&port=61299\
        &token=0123456789abcdef0123456789abcdef&relay=fedcba9876543210fedcba9876543210&table=t1\
        &peer=ea4a6c63ea4a6c63ea4a6c63ea4a6c63ea4a6c63ea4a6c63ea4a6c63ea4a6c63\
        &via=https%3A%2F%2Fnat20-relay.fly.dev%2F&pass=0f1e2d3c0f1e2d3c0f1e2d3c0f1e2d3c0f1e2d3c0f1e2d3c";

    /// nat20-app's `TableLinkTests` reads this same code as the same link.
    #[test]
    fn a_code_says_the_link_in_fewer_squares() {
        assert_eq!(
            code(ROAD),
            "FINEPRINT://T/192.168.100.180:61299/T1/AERUKZ4JVPG66AJDIVTYTK6N54/73OLVGDWKQZBB7W4XKMHMVBSCA\
            /5JFGYY7KJJWGH2SKNRR6USTMMPVEU3DD5JFGYY7KJJWGH2SKNRRQ/B4PC2PAPDYWTYDY6FU6A6HRNHQHR4LJ4B4PC2PA"
        );
        let across = |text: &str| crate::qr::modules(text).len() - 8;
        assert_eq!((across(ROAD), across(&code(ROAD))), (69, 49));
    }

    #[test]
    fn a_link_the_code_cannot_say_is_drawn_whole() {
        let home = "fineprint://table?host=mac.local&port=80&token=0123456789abcdef&table=t1";
        assert_eq!(code(home), "FINEPRINT://T/MAC.LOCAL:80/T1/AERUKZ4JVPG66/-");
        for whole in [
            home.replace("t1", "t_1"),
            home.replace("cdef", "cdeZ"),
            ROAD.replace("nat20-relay", "other"),
            ROAD.replace("pass=0f", "pass=zz"),
        ] {
            assert_eq!(code(&whole), whole);
        }
    }
}
