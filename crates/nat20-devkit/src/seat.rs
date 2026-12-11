//! `nat20-dev seat <id>`: a seat in the terminal at a table of the running `nat20 serve`. It
//! prints every message the table sends, raw, one JSON line each, and takes typed moves: a
//! number picks an option, `/back`, `/take` and `/pass` answer a choice or a reaction, `/<command>`
//! is a seat command (`/sheet`, `/where`, …), `/quit` stops the table, a line starting with `{`
//! goes as it is, and anything else is words. It sits as the phone does: a phone that sits there
//! is closed for good (it stops asking for the seat), so a seated table is refused unless `take`
//! says to. A table that makes model calls still needs the phone's relay (or an all-AI table).

use futures_util::{SinkExt, StreamExt};
use nat20_seat_contract::{
    AdminError, HostMessage, PageCommand, PageMessage, PlayerIntent, SeatCommand, ServerFile,
    TableOpened,
};
use tokio::io::{AsyncBufRead, AsyncBufReadExt};
use tokio_tungstenite::tungstenite::Message;

/// The seat's address at a table of the server on this machine: the token comes from the link the
/// server gives `nat20 qr`. A table a window sits at is refused unless `take`.
pub async fn seat_url(id: &str, take: bool) -> Result<String, String> {
    let file = nat20_table::home::read()
        .map_err(|e| format!("cannot read the server file: {e}"))?
        .ok_or("no server is running: start one with `nat20 serve`.")?;
    seat_url_at(&file, id, take).await
}

/// [`seat_url`] for the server `file` names.
pub async fn seat_url_at(file: &ServerFile, id: &str, take: bool) -> Result<String, String> {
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
    let status = reply.status();
    if status.as_u16() == 401 {
        return Err("the server refused the admin token: is the server file this server's?".into());
    }
    if !status.is_success() {
        let why = reply
            .json::<AdminError>()
            .await
            .map_or_else(|_| status.to_string(), |e| e.message);
        return Err(format!("table {id}: {why}"));
    }
    let opened: TableOpened = reply
        .json()
        .await
        .map_err(|e| format!("the server's answer: {e}"))?;
    if opened.table.seated && !take {
        return Err(format!(
            "a window sits at table {id}: sitting closes it for good; give --take to sit anyway"
        ));
    }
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

/// A frame to send, and whether it answers the open ask (a seat command such as `/sheet` leaves
/// it open).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
    /// The JSON text.
    pub text: String,
    /// Whether it answers the open ask.
    pub answers: bool,
}

/// The frame a typed line sends, given the open ask; an error is said to the terminal only.
/// `/quit` is always the seat's quit command, which answers an open ask with quit too.
pub fn frame_of(line: &str, open: Option<&str>) -> Result<Frame, String> {
    let line = line.trim();
    if line.starts_with('{') {
        return Ok(Frame {
            text: line.to_owned(),
            answers: false,
        });
    }
    if line == "/quit" {
        let quit = PageMessage::Command {
            name: PageCommand::Quit,
        };
        return Ok(Frame {
            text: to_text(&quit)?,
            answers: true,
        });
    }
    let intent = if !line.is_empty() && line.bytes().all(|b| b.is_ascii_digit()) {
        match line.parse::<u32>() {
            Ok(number) if number > 0 => PlayerIntent::Option { number },
            _ => return Err(format!("no option {line}: options start at 1")),
        }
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
    let answers = !matches!(intent, PlayerIntent::Command { .. });
    let id = open.ok_or("the table isn't asking you anything now")?;
    let answer = PageMessage::Intent {
        id: id.to_owned(),
        intent,
    };
    Ok(Frame {
        text: to_text(&answer)?,
        answers,
    })
}

fn to_text(message: &PageMessage) -> Result<String, String> {
    serde_json::to_string(message).map_err(|e| e.to_string())
}

/// Sits at the seat at `url`: resumes from `from` (0 is the whole run), prints what comes, sends
/// what is typed, until the table closes the socket or the input ends; either way the socket is
/// closed with a close frame. A line that isn't UTF-8 is read lossily.
pub async fn sit(
    url: &str,
    from: u64,
    mut input: impl AsyncBufRead + Unpin,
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
    // `read_until` keeps what it read across a cancelled select, so a line is only taken whole.
    let mut buf = Vec::new();
    // The open ask, and the one last answered: a refused answer leaves that ask open.
    let (mut open, mut answered): (Option<String>, Option<String>) = (None, None);
    let mut hello = true;
    loop {
        tokio::select! {
            frame = socket.next() => match frame {
                Some(Ok(Message::Text(text))) => {
                    print(&text);
                    match serde_json::from_str(&text) {
                        Ok(HostMessage::Hello { wire, hash, .. }) if hello => {
                            hello = false;
                            let ours = nat20_table::wire::seat();
                            if wire != ours.version || hash != ours.hash {
                                print("# the table speaks another seat wire than this build: rebuild one of them");
                            }
                        }
                        Ok(HostMessage::Ask { id, .. }) => (open, answered) = (Some(id), None),
                        Ok(HostMessage::Refused { .. }) => {
                            if let Some(id) = answered.take() {
                                open = Some(id);
                            }
                        }
                        _ => {}
                    }
                }
                Some(Ok(Message::Close(why))) => {
                    print(&format!("# the table closed the seat{}", why.map(|w| format!(": {}", w.reason)).unwrap_or_default()));
                    // Sends the close reply tungstenite queued.
                    let _ = socket.close(None).await;
                    return Ok(());
                }
                Some(Ok(_)) => {}
                Some(Err(e)) => return Err(e.to_string()),
                None => return Ok(()),
            },
            read = input.read_until(b'\n', &mut buf) => {
                if read.map_err(|e| e.to_string())? == 0 {
                    let _ = socket.close(None).await;
                    return Ok(());
                }
                let line = String::from_utf8_lossy(&buf).into_owned();
                buf.clear();
                match frame_of(&line, open.as_deref()) {
                    Ok(frame) => {
                        socket.send(Message::text(frame.text)).await.map_err(|e| e.to_string())?;
                        if frame.answers {
                            answered = open.take();
                        }
                    }
                    Err(why) => print(&format!("# {why}")),
                }
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    fn sent(line: &str, open: Option<&str>) -> Value {
        serde_json::from_str(&frame_of(line, open).expect("a frame").text).expect("JSON")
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
        // `/quit` is the seat's quit command whether an ask is open or not.
        for open in [ask, None] {
            assert_eq!(
                sent("/quit", open),
                json!({"type": "command", "name": "quit"})
            );
        }
        assert!(frame_of("2", ask).expect("an option").answers);
        assert!(!frame_of("/sheet", ask).expect("a command").answers);
        assert!(frame_of("0", ask).unwrap_err().contains("start at 1"));
        assert!(frame_of("99999999999", ask).is_err());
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
