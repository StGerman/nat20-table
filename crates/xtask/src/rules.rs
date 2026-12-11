// DEPRECATED(CON-56): drop; the TS parity test it serves goes with the TS table, and byte-equal
// output with it (N02 dropped by Stas, 2026-12-11).
//! `cargo run -p xtask -- rules < calls.json`: the table's small rules as `nat20_table` runs them
//! (`floor`, `mentions`, `reactions`, `fallen`, `fight_words`, `guide`), for
//! `game/test/rules-parity.test.ts` (CON-53). The input is a list of calls, each `{"fn": <the TS
//! function's name>, "args": {...}}` with the arguments by name; the output is the list of their
//! results, `null` where the TS returns `undefined`.

use std::collections::{HashMap, HashSet};
use std::io::Read;

use nat20_api_contract::{ActionCost, ActionOption, Event, Handle, LifeState, TurnBudget};
use nat20_seat_contract::Language;
use nat20_table::floor::{self, Address, Hand, NamingLine};
use nat20_table::reactions::{self, Trigger};
use nat20_table::{fallen, fight_words, guide, mentions};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value, json};

#[derive(Deserialize)]
struct Call {
    #[serde(rename = "fn")]
    name: String,
    #[serde(default)]
    args: Map<String, Value>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Line {
    text: String,
    #[serde(default)]
    address_only: Option<bool>,
}

/// One call's arguments, read by name.
struct Args(Map<String, Value>);

impl Args {
    fn get<T: DeserializeOwned>(&self, name: &str) -> T {
        let value = self.0.get(name).cloned().unwrap_or(Value::Null);
        serde_json::from_value(value).unwrap_or_else(|e| fail(&format!("{name}: {e}")))
    }
}

/// Runs `rules`.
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
    match call.name.as_str() {
        "handAnswer" => json!(floor::hand_answer(&a.get::<String>("text"))),
        "floorNamedIn" => {
            let lines: Vec<NamingLine> = a
                .get::<Vec<Line>>("lines")
                .into_iter()
                .map(|l| NamingLine {
                    text: l.text,
                    address_only: l.address_only.unwrap_or(false),
                })
                .collect();
            json!(floor::named_in(
                &lines,
                &a.get::<Vec<Handle>>("players"),
                &a.get::<HashMap<Handle, Vec<String>>>("names"),
            ))
        }
        "speakingOrder" => json!(floor::speaking_order(
            &a.get::<HashMap<Handle, Hand>>("hands"),
            &a.get::<Vec<Handle>>("seats"),
            a.get("round"),
        )),
        "handOff" => json!(floor::hand_off(
            &a.get::<Vec<Address>>("addresses"),
            &a.get::<Vec<Handle>>("queue"),
            &a.get::<Vec<Handle>>("players"),
            a.get("used"),
        )),
        "mentionsNamedIn" => json!(mentions::named_in(
            &a.get::<String>("text"),
            &a.get::<Vec<mentions::RosterNames>>("roster"),
        )),
        "doerAfter" => json!(reactions::doer_after(
            &a.get::<Vec<Event>>("events"),
            a.get("doer")
        )),
        "triggerIn" => json!(reactions::trigger_in(
            &a.get::<Vec<Event>>("events"),
            &a.get::<Vec<Handle>>("party"),
            &a.get::<Vec<Handle>>("players"),
            a.get("doer"),
        )),
        "mayReact" => json!(reactions::may_react(
            &a.get::<Trigger>("trigger"),
            &a.get::<Vec<Handle>>("players"),
            &a.get::<HashSet<Handle>>("conscious"),
            a.get::<Option<Handle>>("next").as_ref(),
        )),
        "lifts" => json!(fallen::lifts(&a.get::<ActionOption>("option"))),
        "liftsOn" => json!(fallen::lifts_on(
            &a.get::<Vec<ActionOption>>("options"),
            &a.get::<Vec<Handle>>("fallen"),
            a.get::<Option<TurnBudget>>("budget").as_ref(),
        )),
        "isFallen" => json!(fallen::is_fallen(a.get::<LifeState>("life"))),
        "turnOutcome" => json!(fallen::turn_outcome(
            &a.get::<Vec<Event>>("events"),
            &a.get::<Handle>("handle"),
            &a.get::<Vec<Handle>>("fallen"),
        )),
        "repeatedWords" => json!(fight_words::repeated_words(
            &a.get::<Vec<String>>("lines"),
            &a.get::<Vec<String>>("names"),
            a.get::<Option<usize>>("limit").unwrap_or(15),
        )),
        "usedWordsLine" => json!(fight_words::used_words_line(
            &a.get::<Vec<String>>("lines"),
            &a.get::<Vec<String>>("names"),
        )),
        "cardText" => json!(guide::card_text(
            &a.get::<String>("id"),
            a.get::<Option<String>>("summary").as_deref(),
            a.get::<Language>("lang"),
        )),
        "costText" => json!(guide::cost_text(
            a.get::<Option<ActionCost>>("cost").as_ref(),
            a.get::<Language>("lang"),
        )),
        other => fail(&format!("no rule {other}")),
    }
}

fn fail(why: &str) -> ! {
    eprintln!("xtask rules: {why}");
    std::process::exit(1);
}
