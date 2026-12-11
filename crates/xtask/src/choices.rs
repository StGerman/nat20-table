// DEPRECATED(CON-56): drop; the TS parity test it serves goes with the TS table, and byte-equal
// output with it (N02 dropped by Stas, 2026-12-11).
//! `cargo run -p xtask -- choices < calls.json`: the human's numbered decisions as
//! `nat20_table::choices` makes them, for `game/test/choices-parity.test.ts` (CON-53). The input
//! is a list of calls, each `{"fn": <the TS function's name>, "args": {...}}`; `names` are the
//! seat's names ([`crate::names`]), and the seat's words are in their language. The output is the
//! list of their results.

use std::io::Read;

use nat20_api_contract::{
    ActionOption, CardDm, CardPlayer, Handle, LevelUpChoice, State, TurnBudget, WorldPlayer,
};
use nat20_table::choices::{self, CardSeen, Listing, SeatTalk};
use nat20_table::words::Seat;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::names::Names;

#[derive(Deserialize)]
struct Call {
    #[serde(rename = "fn")]
    name: String,
    #[serde(default)]
    args: Map<String, Value>,
}

/// What `legal_actions` answers, as the choices read it.
#[derive(Deserialize)]
struct Listed {
    options: Vec<ActionOption>,
    #[serde(default)]
    can_end_turn: bool,
    #[serde(default)]
    budget: Option<TurnBudget>,
}

struct Args(Map<String, Value>);

impl Args {
    fn get<T: DeserializeOwned>(&self, name: &str) -> T {
        let value = self.0.get(name).cloned().unwrap_or(Value::Null);
        serde_json::from_value(value).unwrap_or_else(|e| fail(&format!("{name}: {e}")))
    }
}

/// Runs `choices`.
pub fn run() {
    let mut input = String::new();
    std::io::stdin()
        .read_to_string(&mut input)
        .unwrap_or_else(|e| fail(&format!("read stdin: {e}")));
    let calls: Vec<Call> =
        serde_json::from_str(&input).unwrap_or_else(|e| fail(&format!("read calls: {e}")));
    let out: Vec<Value> = calls.into_iter().map(call).collect();
    println!("{}", Value::Array(out));
}

fn call(call: Call) -> Value {
    let a = Args(call.args);
    let names = a.get::<Names>("names").seat();
    let talk = SeatTalk {
        words: Seat(names.language),
        names: &names,
    };
    match call.name.as_str() {
        "buildChoices" => {
            let result: Listed = a.get("result");
            let listing = Listing {
                options: &result.options,
                can_end_turn: result.can_end_turn,
                budget: result.budget.as_ref(),
            };
            value(&choices::build_choices(
                &listing,
                a.get::<Option<State>>("state").as_ref(),
                a.get("combat"),
                talk,
                a.get::<Option<bool>>("rested").unwrap_or(false),
            ))
        }
        "roadChoices" => value(&choices::road_choices(
            &a.get::<WorldPlayer>("world"),
            a.get("first"),
            a.get::<Option<Handle>>("human").as_ref(),
            talk,
        )),
        "cardChoices" => {
            let card: Value = a.get("card");
            let me: Option<Handle> = a.get("me");
            let (choices, preset) = if card.get("zone").is_some() {
                let card: CardDm = from(card);
                choices::card_choices(&CardSeen::dm(&card), talk.words, me.as_ref(), &names)
            } else {
                let card: CardPlayer = from(card);
                choices::card_choices(&CardSeen::player(&card), talk.words, me.as_ref(), &names)
            };
            serde_json::json!({"choices": value(&choices), "preset": preset})
        }
        "takesMove" => {
            let ids: Vec<String> = a.get("ids");
            value(&choices::takes_move(ids.iter().map(String::as_str)))
        }
        "levelUpChoices" => value(&choices::level_up_choices(
            &a.get::<LevelUpChoice>("choice"),
            &a.get::<Option<Vec<String>>>("picked").unwrap_or_default(),
            talk,
        )),
        "fightOnly" => value(&choices::fight_only(&a.get::<String>("id"))),
        other => fail(&format!("no choices {other}")),
    }
}

fn from<T: DeserializeOwned>(value: Value) -> T {
    serde_json::from_value(value).unwrap_or_else(|e| fail(&e.to_string()))
}

/// A result as the wire writes it: through its text, so an `f32` reads as its shortest form.
fn value<T: Serialize>(result: &T) -> Value {
    let text = serde_json::to_string(result).unwrap_or_else(|e| fail(&e.to_string()));
    serde_json::from_str(&text).unwrap_or_else(|e| fail(&e.to_string()))
}

fn fail(why: &str) -> ! {
    eprintln!("xtask choices: {why}");
    std::process::exit(1);
}
