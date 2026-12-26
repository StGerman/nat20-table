//! Scratch, never committed: scene 1 of the Mill on the real model with a scripted player at the
//! human's seat, to see the suggested moves (AGT-181). `live_moves <run folder>`.

use std::{path::PathBuf, sync::Arc, time::Duration};

use nat20_devkit::suggestions;
use nat20_seat_contract::Language;
use nat20_table::{
    live::{LiveOptions, MODEL, cast, play},
    responses::DirectTransport,
    seat::{OUTBOX, Outgoing, SeatConfig, SeatHandle},
};
use serde_json::{Value, json};
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;

/// What the player does at each question: a row as it stands, a row changed, or own words.
const PLAY: [(u32, &str); 12] = [
    (0, "Здравствуйте. Так что у вас стряслось с колесом?"),
    (2, ""),
    (0, "Бертил, кем вам приходится Венна?"),
    (3, ""),
    (0, "Двадцать золотых мало. Накиньте за риск."),
    (1, ""),
    (2, " И кто её видел последним?"),
    (0, "Подхожу к женщинам у колодца и спрашиваю, чего они замолчали."),
    (3, ""),
    (1, ""),
    (2, ""),
    (0, "Ладно, договорились. Идём к мельнице."),
];

#[tokio::main]
async fn main() {
    let run = PathBuf::from(std::env::args().nth(1).expect("the run folder"));
    let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let token = std::env::var_os("NAT20_CHATGPT_TOKEN_FILE").expect("NAT20_CHATGPT_TOKEN_FILE");
    let transport = Arc::new(DirectTransport::new(&PathBuf::from(token)).expect("the sign-in"));
    let stop = CancellationToken::new();
    let config = SeatConfig {
        run: "r".into(),
        language: Language::Ru,
        handle: "bren".into(),
        title: String::new(),
        names: None,
        tape: None,
    };
    let seat = SeatHandle::spawn(config, CancellationToken::new());
    let (out, window) = mpsc::channel(OUTBOX);
    seat.connect(1, out).await;
    let voice = json!({"type": "voice", "voice": "plain"});
    seat.frame(1, voice.to_string()).await;
    let player = tokio::spawn(sit(seat.clone(), window, stop.clone()));
    let mut options = LiveOptions::for_seat(true);
    // The cheap table: every agent on the default model.
    options.dm.0 = MODEL.into();
    options.own_models.clear();
    options.language = Language::Ru;
    options.time_limit = Duration::from_secs(15 * 60);
    let cast = cast(&repo, "the_silent_mill", true).expect("the cast");
    let game = play(cast, options, &run, transport, Some(seat), stop);
    match tokio::time::timeout(Duration::from_secs(20 * 60), game).await {
        Ok(Ok(_)) => println!("The run ended."),
        Ok(Err(why)) => println!("The run failed: {why}"),
        Err(_) => println!("The run was cut after 20 minutes."),
    }
    player.abort();
    let asked = suggestions::read(&run).expect("the record");
    for line in suggestions::report(&[asked], None).await.lines {
        println!("{line}");
    }
}

/// Answers each open question once its rows came or won't, then stops the run.
async fn sit(seat: SeatHandle, mut window: mpsc::Receiver<Outgoing>, stop: CancellationToken) {
    let mut ask: Option<(String, String)> = None;
    let mut turn = 0;
    while let Some(message) = window.recv().await {
        let Outgoing::Text(text) = message else {
            continue;
        };
        let message: Value = serde_json::from_str(&text).expect("a message");
        match message["type"].as_str() {
            Some("event") if message["event"]["kind"] == "narration" => {
                println!("> {}", message["event"]["text"]);
            }
            Some("ask") => {
                let id = message["id"].as_str().unwrap_or_default().to_owned();
                let kind = message["prompt"]["kind"].as_str().unwrap_or_default().to_owned();
                println!("[ask {id} {kind}]");
                if kind != "explore" {
                    // Nothing but the open questions is under test: words, or a pass.
                    let pass = json!({"kind": "text", "text": "Нет."});
                    send(&seat, &id, pass, None).await;
                }
                ask = Some((id, kind));
            }
            Some("suggest") if message["state"] != "waiting" => {
                let Some((id, _)) = ask.clone() else {
                    continue;
                };
                println!("[rows {}]", message["rows"]);
                if turn == PLAY.len() {
                    stop.cancel();
                    let quit = json!({"kind": "command", "name": "quit"});
                    send(&seat, &id, quit, None).await;
                    return;
                }
                let (row, words) = PLAY[turn];
                turn += 1;
                let offered = usize::try_from(row)
                    .ok()
                    .and_then(|row| message["rows"][row.checked_sub(1)?].as_str());
                let intent = match offered {
                    Some(line) => json!({"kind": "text", "text": format!("{line}{words}"),
                        "suggestion": {"n": row, "edited": !words.is_empty()}}),
                    None if words.is_empty() => json!({"kind": "text", "text": "Слушаю дальше."}),
                    None => json!({"kind": "text", "text": words}),
                };
                let tapped = if offered.is_some() { vec![row] } else { Vec::new() };
                println!("< {}", intent["text"]);
                tokio::time::sleep(Duration::from_secs(1)).await;
                let met = json!({"seen": message["state"] == "rows", "tapped": tapped});
                send(&seat, &id, intent, Some(met)).await;
            }
            _ => {}
        }
    }
}

async fn send(seat: &SeatHandle, ask: &str, intent: Value, met: Option<Value>) {
    let mut message = json!({"type": "intent", "id": ask, "intent": intent});
    if let Some(met) = met {
        message["suggestions"] = met;
    }
    seat.frame(1, message.to_string()).await;
}
