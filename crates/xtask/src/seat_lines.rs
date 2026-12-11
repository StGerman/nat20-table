// DEPRECATED(CON-56): drop; the TS parity test it serves goes with the TS table, and byte-equal
// output with it (N02 dropped by Stas, 2026-12-11).
//! `cargo run -p xtask -- seat-lines < cases.json`: engine events as `nat20_table::seat_lines`
//! writes them for the seat, for `game/test/seat-lines-parity.test.ts` (CON-53). The input is a
//! list of setups, each the run's names (`lang`, the pack's Russian names `ru`, the people book,
//! the creatures `standing` in sight, the names `learn`ed), the events to write with their context
//! (`human`, `site`, `party`, `card`) and calls of the names' own methods; the output is, per
//! setup, `{"lines": [...], "names": [...]}`, a line `null` where the seat shows nothing.

use std::collections::HashMap;
use std::io::Read;

use nat20_api_contract::{CardTarget, Event, Handle};
use nat20_seat_contract::Language;
use nat20_table::seat_lines::{
    CardOnSeat, PackPerson, PartyPerson, PeopleBook, SeatContext, SeatNames, SeatSite, coin_phrase,
    coins_ru, purse_ru, seat_line, your_line,
};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
struct Setup {
    lang: Language,
    #[serde(default)]
    ru: indexmap::IndexMap<String, String>,
    #[serde(default)]
    party: Vec<PartyPerson>,
    #[serde(default)]
    npcs: Vec<PackPerson>,
    #[serde(default)]
    standing: Vec<Handle>,
    #[serde(default)]
    learn: Vec<(String, String)>,
    #[serde(default)]
    lines: Vec<Line>,
    #[serde(default)]
    names: Vec<Call>,
}

#[derive(Deserialize)]
struct Line {
    event: Event,
    human: Option<String>,
    site: SeatSite,
    party: Option<Vec<Handle>>,
    card: Option<Card>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Card {
    id: Option<String>,
    target: CardTarget,
    text: String,
    choices: HashMap<String, String>,
    own_move: Option<String>,
}

#[derive(Deserialize)]
struct Call {
    name: String,
    #[serde(default)]
    args: Vec<Value>,
}

/// Runs `seat-lines`.
pub fn run() {
    let mut text = String::new();
    if let Err(e) = std::io::stdin().read_to_string(&mut text) {
        fail(&format!("seat-lines: stdin: {e}"));
    }
    let setups: Vec<Setup> =
        serde_json::from_str(&text).unwrap_or_else(|e| fail(&format!("seat-lines: {e}")));
    let out: Vec<Value> = setups.into_iter().map(setup).collect();
    println!("{}", serde_json::to_string(&out).expect("json"));
}

fn setup(s: Setup) -> Value {
    let people = PeopleBook {
        lines: HashMap::new(),
        party: s.party,
        npcs: s.npcs,
    };
    let mut names = SeatNames::new(s.lang, s.ru, people);
    names.seeing(&s.standing);
    for (handle, name) in &s.learn {
        names.learn(handle, name);
    }
    let lines: Vec<Option<String>> = s
        .lines
        .iter()
        .map(|line| {
            let card = line.card.as_ref().map(|c| CardOnSeat {
                id: c.id.clone(),
                target: c.target,
                text: c.text.clone(),
                choices: c.choices.clone(),
                own_move: c.own_move.clone(),
            });
            let ctx = SeatContext {
                names: &names,
                human: line.human.as_deref(),
                site: line.site,
                party: line.party.as_deref(),
                card: card.as_ref(),
            };
            seat_line(&line.event, &ctx)
        })
        .collect();
    let calls: Vec<Value> = s.names.iter().map(|call| name_call(&names, call)).collect();
    json!({"lines": lines, "names": calls})
}

fn name_call(n: &SeatNames, call: &Call) -> Value {
    let s = |i: usize| call.args.get(i).and_then(Value::as_str).unwrap_or_default();
    let os = |i: usize| call.args.get(i).and_then(Value::as_str);
    let u = |i: usize| call.args.get(i).and_then(Value::as_u64).unwrap_or_default() as u32;
    match call.name.as_str() {
        "who" => json!(n.who(s(0))),
        "all" => json!(n.all()),
        "named" => json!(n.named(s(0))),
        "person" => json!(n.person(s(0))),
        "place" => json!(n.place(s(0), os(1))),
        "good" => json!(n.good(s(0))),
        "anchor" => json!(n.anchor(s(0), s(1))),
        "thing" => json!(n.thing(s(0), s(1))),
        "option" => json!(n.option(s(0), s(1))),
        "variant" => json!(n.variant(s(0), s(1))),
        "levelUpLine" => json!(n.level_up_line(s(0), os(1))),
        "summary" => json!(n.summary(s(0), os(1))),
        "coinPhrase" => json!(coin_phrase(u(0))),
        "coinsRu" => json!(coins_ru(u(0))),
        "purseRu" => json!(purse_ru(u(0), u(1), u(2), u(3), u(4))),
        "yourLine" => {
            let event: Event =
                serde_json::from_value(call.args.first().cloned().unwrap_or_default())
                    .unwrap_or_else(|e| fail(&format!("seat-lines: yourLine: {e}")));
            json!(your_line(&event, s(1)))
        }
        other => fail(&format!("seat-lines: no names call {other}")),
    }
}

fn fail(message: &str) -> ! {
    eprintln!("{message}");
    std::process::exit(2)
}
