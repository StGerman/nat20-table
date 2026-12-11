//! `nat20-dev seat <id>`: a seat in the terminal at a table of the running `nat20 serve`. It
//! prints every message the table sends, raw, one JSON line each, and takes typed moves: a
//! number picks an option, `/back`, `/take` and `/pass` answer a choice or a reaction, `/<command>`
//! is a seat command (`/sheet`, `/where`, …), `/quit` stops the table, a line starting with `{`
//! goes as it is, and anything else is words. It sits as the phone does, so the phone, if one
//! sits there, is closed while it does; a table that makes model calls still needs the phone's
//! relay (or an all-AI table) for them.

use futures_util::{SinkExt, StreamExt};
use nat20_seat_contract::{
    HostMessage, PageCommand, PageMessage, PlayerIntent, SeatCommand, TableOpened,
};
use tokio::io::{AsyncBufRead, AsyncBufReadExt};
use tokio_tungstenite::tungstenite::Message;

/// The seat's address at a table of the server on this machine: the token comes from the link the
/// server gives `nat20 qr`.
pub async fn seat_url(id: &str) -> Result<String, String> {
    let file = nat20_table::home::read()
        .map_err(|e| format!("cannot read the server file: {e}"))?
        .ok_or("no server is running: start one with `nat20 serve`.")?;
    let reply = nat20_table::http::builder()
        .timeout(std::time::Duration::from_secs(10))
        // The admin token goes to this machine only, never through a proxy.
        .no_proxy()
        .build()
        .map_err(|e| e.to_string())?
        .get(format!("http://127.0.0.1:{}/admin/tables/{id}", file.port))
        .bearer_auth(&file.token)
        .send()
        .await
        .map_err(|_| "the server does not answer: start one with `nat20 serve`.".to_owned())?;
    if !reply.status().is_success() {
        return Err(format!("the server has no table {id} ({})", reply.status()));
    }
    let opened: TableOpened = reply
        .json()
        .await
        .map_err(|e| format!("the server's answer: {e}"))?;
    let token = query(&opened.link, "token").ok_or("the table's link has no token")?;
    Ok(format!(
        "ws://127.0.0.1:{}/table/{id}/seat?token={token}",
        file.port
    ))
}

/// One parameter of a link's query.
fn query<'a>(link: &'a str, key: &str) -> Option<&'a str> {
    let (_, query) = link.split_once('?')?;
    query
        .split('&')
        .filter_map(|pair| pair.split_once('='))
        .find(|(k, _)| *k == key)
        .map(|(_, v)| v)
}

/// The frame a typed line sends, given the last ask the table sent; an error is said to the
/// terminal only. An answer to an ask already closed is the table's to refuse, and it says so.
pub fn frame_of(line: &str, open: Option<&str>) -> Result<String, String> {
    let line = line.trim();
    if line.starts_with('{') {
        return Ok(line.to_owned());
    }
    if line == "/quit" && open.is_none() {
        let quit = PageMessage::Command {
            name: PageCommand::Quit,
        };
        return to_text(&quit);
    }
    let intent = if let Ok(number) = line.parse::<u32>() {
        PlayerIntent::Option { number }
    } else {
        match line {
            "" => return Err("nothing typed".into()),
            "/back" => PlayerIntent::Back {},
            "/take" => PlayerIntent::Reaction { take: true },
            "/pass" => PlayerIntent::Reaction { take: false },
            _ => match line.strip_prefix('/') {
                Some(name) => PlayerIntent::Command {
                    name: serde_json::from_value::<SeatCommand>(name.into())
                        .map_err(|_| format!("no seat command /{name}"))?,
                },
                None => PlayerIntent::Text {
                    text: line.to_owned(),
                    suggestion: None,
                },
            },
        }
    };
    let id = open.ok_or("the table hasn't asked you anything yet")?;
    let answer = PageMessage::Intent {
        id: id.to_owned(),
        intent,
    };
    to_text(&answer)
}

fn to_text(message: &PageMessage) -> Result<String, String> {
    serde_json::to_string(message).map_err(|e| e.to_string())
}

/// Sits at the seat at `url`: resumes from `from` (0 is the whole run), prints what comes, sends
/// what is typed, until the table closes the socket or the input ends.
pub async fn sit(
    url: &str,
    from: u64,
    input: impl AsyncBufRead + Unpin,
    mut print: impl FnMut(&str),
) -> Result<(), String> {
    let (mut socket, _) = tokio_tungstenite::connect_async(url).await.map_err(|e| {
        format!(
            "cannot sit at {}: {e}",
            url.split('?').next().unwrap_or(url)
        )
    })?;
    let resume = to_text(&PageMessage::Resume { seq: from })?;
    socket
        .send(Message::text(resume))
        .await
        .map_err(|e| e.to_string())?;
    let mut lines = input.lines();
    let mut open: Option<String> = None;
    loop {
        tokio::select! {
            frame = socket.next() => match frame {
                Some(Ok(Message::Text(text))) => {
                    print(&text);
                    if let Ok(HostMessage::Ask { id, .. }) = serde_json::from_str(&text) {
                        open = Some(id);
                    }
                }
                Some(Ok(Message::Close(why))) => {
                    print(&format!("# the table closed the seat{}", why.map(|w| format!(": {}", w.reason)).unwrap_or_default()));
                    return Ok(());
                }
                Some(Ok(_)) => {}
                Some(Err(e)) => return Err(e.to_string()),
                None => return Ok(()),
            },
            line = lines.next_line() => match line.map_err(|e| e.to_string())? {
                None => return Ok(()),
                Some(line) => match frame_of(&line, open.as_deref()) {
                    Ok(frame) => {
                        socket.send(Message::text(frame)).await.map_err(|e| e.to_string())?;
                    }
                    Err(why) => print(&format!("# {why}")),
                },
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    fn sent(line: &str, open: Option<&str>) -> Value {
        serde_json::from_str(&frame_of(line, open).expect("a frame")).expect("JSON")
    }

    #[test]
    fn typed_lines_become_seat_messages() {
        let ask = Some("a3");
        assert_eq!(
            sent("2", ask),
            json!({"type": "intent", "id": "a3", "intent": {"kind": "option", "number": 2}})
        );
        assert_eq!(
            sent("I open the door", ask)["intent"],
            json!({"kind": "text", "text": "I open the door"})
        );
        assert_eq!(sent("/back", ask)["intent"], json!({"kind": "back"}));
        assert_eq!(
            sent("/take", ask)["intent"],
            json!({"kind": "reaction", "take": true})
        );
        assert_eq!(
            sent("/sheet", ask)["intent"],
            json!({"kind": "command", "name": "sheet"})
        );
        assert_eq!(
            sent("/quit", ask)["intent"],
            json!({"kind": "command", "name": "quit"})
        );
        assert_eq!(
            sent("/quit", None),
            json!({"type": "command", "name": "quit"})
        );
        assert_eq!(
            sent(r#"{"type":"resume","seq":4}"#, None),
            json!({"type": "resume", "seq": 4})
        );
        assert!(frame_of("2", None).is_err());
        assert!(frame_of("/fly", ask).unwrap_err().contains("/fly"));
        assert!(frame_of("  ", ask).is_err());
    }

    #[test]
    fn the_token_comes_from_the_link() {
        let link = "fineprint://table?host=10.0.0.2&port=7000&token=abc123&relay=r9&table=t2";
        assert_eq!(query(link, "token"), Some("abc123"));
        assert_eq!(query(link, "table"), Some("t2"));
        assert_eq!(query(link, "nope"), None);
    }
}
