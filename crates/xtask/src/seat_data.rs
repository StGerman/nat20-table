// DEPRECATED(CON-56): drop; the TS parity test it serves goes with the TS table, and byte-equal
// output with it (N02 dropped by Stas, 2026-12-11).
//! `cargo run -p xtask -- seat-data < calls.json`: the seat's data as `nat20_table::situation`,
//! `nat20_table::seat_data` and `nat20_table::seat_map` make it, for
//! `game/test/seat-data-parity.test.ts` (CON-53). The input is a list of calls, each
//! `{"fn": <the TS function's name>, "args": {...}}` with the arguments by name; `names` are the
//! seat's names ([`crate::names`]). A map call reads `worlds/<world>/sheets/layout.json`. The
//! output is the list of their results, `null` for `undefined`.

use std::collections::HashSet;
use std::io::Read;
use std::path::Path;

use nat20_api_contract::{
    ActionOption, CardPlayer, Event, Handle, MarginNoteDm, Sheet, State, TurnBudget,
    UnavailableOption, WorldPlayer,
};
use nat20_seat_contract::{Language, SeatMap, TableEvent};
use nat20_table::seat_data::{self, CardWords};
use nat20_table::seat_map::{self, MapInput};
use nat20_table::situation;
use serde::Deserialize;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

use crate::names::Names;

#[derive(Deserialize)]
struct Call {
    #[serde(rename = "fn")]
    name: String,
    #[serde(default)]
    args: Map<String, Value>,
}

/// What `legal_actions` answers, as the seat's data reads it.
#[derive(Deserialize)]
struct Listing {
    options: Vec<ActionOption>,
    #[serde(default)]
    unavailable: Vec<UnavailableOption>,
    #[serde(default)]
    budget: Option<TurnBudget>,
}

/// A card's words in the run's language, as `cardData` takes them.
#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct Words {
    #[serde(default)]
    text: Option<String>,
    #[serde(default)]
    choices: Option<Vec<(String, String)>>,
    #[serde(default)]
    own_move: Option<String>,
}

struct Args(Map<String, Value>);

impl Args {
    fn get<T: DeserializeOwned>(&self, name: &str) -> T {
        let value = self.0.get(name).cloned().unwrap_or(Value::Null);
        serde_json::from_value(value).unwrap_or_else(|e| fail(&format!("{name}: {e}")))
    }
}

/// Runs `seat-data`.
pub fn run(root: &Path) {
    let mut input = String::new();
    std::io::stdin()
        .read_to_string(&mut input)
        .unwrap_or_else(|e| fail(&format!("read stdin: {e}")));
    let calls: Vec<Call> =
        serde_json::from_str(&input).unwrap_or_else(|e| fail(&format!("read calls: {e}")));
    let out: Vec<Value> = calls.into_iter().map(|c| call(root, c)).collect();
    println!("{}", Value::Array(out));
}

fn call(root: &Path, call: Call) -> Value {
    let a = Args(call.args);
    let names = || a.get::<Names>("names").seat();
    match call.name.as_str() {
        "situationOf" => {
            let listing: Option<Listing> = a.get("options");
            value(&situation::situation_of(
                &a.get::<State>("state"),
                a.get::<Option<Handle>>("turn").as_ref(),
                listing.as_ref().map(|l| l.options.as_slice()),
                &names(),
            ))
        }
        "peopleOf" => {
            let names = names();
            value(&situation::people_of(
                &a.get::<State>("state"),
                &names,
                &names.people,
            ))
        }
        "eventNames" => value(&seat_data::event_names(&a.get::<Event>("event"), &names())),
        "unavailableOf" => {
            let listing: Listing = a.get("result");
            value(&seat_data::unavailable_of(
                &listing.unavailable,
                listing.budget.as_ref(),
                &names(),
                a.get::<Option<Sheet>>("sheet").as_ref(),
            ))
        }
        "usesOf" => value(&seat_data::uses_of(&a.get::<Sheet>("sheet"), &names())),
        "sheetData" => value(&seat_data::sheet_data(&a.get::<Sheet>("sheet"), &names())),
        "cardData" => {
            let words: Option<Words> = a.get("words");
            let words = words.unwrap_or_default();
            let words = CardWords {
                text: words.text,
                choices: words.choices.map(|c| c.into_iter().collect()),
                own_move: words.own_move,
            };
            value(&seat_data::card_data(
                &a.get::<CardPlayer>("card"),
                &a.get::<String>("decides"),
                &names(),
                &words,
                a.get::<Option<String>>("fell").as_deref(),
            ))
        }
        "roadData" => value(&seat_data::road_data(
            &a.get::<WorldPlayer>("world"),
            &names(),
        )),
        "positionsOf" => value(&seat_data::positions_of(&a.get::<State>("state"), &names())),
        "textOnly" => value(&seat_data::text_only(&a.get::<TableEvent>("event"))),
        "notesShown" => {
            let told: HashSet<String> = a.get("told");
            let shown =
                seat_map::notes_shown(&a.get::<Vec<MarginNoteDm>>("notes"), |d| told.contains(d));
            let mut shown: Vec<(String, bool)> = shown.into_iter().collect();
            shown.sort();
            value(&shown)
        }
        "seatMapOf" => {
            let world: String = a.get("world");
            let site: Option<String> = a.get("site");
            let source =
                seat_map::read_map_source(&root.join("worlds").join(world), site.as_deref())
                    .unwrap_or_else(|e| fail(&e))
                    .unwrap_or_else(|| fail("no map"));
            let told: HashSet<String> = a.get("told");
            let told = |d: &str| told.contains(d);
            let notes: Vec<MarginNoteDm> = a.get("notes");
            let known: HashSet<String> = a.get("known");
            let here: Option<String> = a.get("here");
            let input = MapInput {
                source: &source,
                language: a.get::<Language>("language"),
                notes: &notes,
                told: &told,
                known: &known,
                here: here.as_deref(),
            };
            value(&seat_map::seat_map_of(
                &input,
                a.get::<Option<SeatMap>>("last").as_ref(),
            ))
        }
        "sameMap" => value(&seat_map::same_map(
            a.get::<Option<SeatMap>>("a").as_ref(),
            &a.get::<SeatMap>("b"),
        )),
        "mapArt" => value(&seat_map::map_art(&a.get::<SeatMap>("map"))),
        other => fail(&format!("no seat data {other}")),
    }
}

/// A result as the wire writes it: through its text, so an `f32` reads as its shortest form
/// (`-5.4`), as the seat sends it, and not as the `f64` it widens to in a `Value`.
fn value<T: Serialize>(result: &T) -> Value {
    let text = serde_json::to_string(result).unwrap_or_else(|e| fail(&e.to_string()));
    serde_json::from_str(&text).unwrap_or_else(|e| fail(&e.to_string()))
}

fn fail(why: &str) -> ! {
    eprintln!("xtask seat-data: {why}");
    std::process::exit(1);
}
