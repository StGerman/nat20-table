//! `cargo run -p xtask -- views < calls.json`: the text views as `nat20_table::view` and
//! `nat20_table::seat_views` write them, for `game/test/views-parity.test.ts` (CON-53). The
//! input is a list of calls, each `{"fn": <the TS function's name>, "args": {...}}` with the
//! arguments by name; a Russian view's `names` are the seat's names (`ru`, `party`, `npcs`,
//! `standing`, `learn`). The output is the list of their results, `null` for `undefined`.

use std::collections::{HashMap, HashSet};
use std::io::Read;

use indexmap::IndexMap;
use nat20_api_contract::{
    ActionOption, Event, Handle, OfferedCard, Sheet, State, TurnBudget, WorldDm, WorldPlayer,
};
use nat20_seat_contract::Language;
use nat20_table::seat_lines::{PackPerson, PartyPerson, PeopleBook, SeatNames};
use nat20_table::{seat_views, view};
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

/// What `legal_actions` answers, as `formatOptions` reads it.
#[derive(Deserialize)]
struct Listing {
    options: Vec<ActionOption>,
    can_end_turn: bool,
    #[serde(default)]
    budget: Option<TurnBudget>,
}

/// The seat's names for a Russian view.
#[derive(Deserialize)]
struct Names {
    #[serde(default)]
    ru: IndexMap<String, String>,
    #[serde(default)]
    party: Vec<PartyPerson>,
    #[serde(default)]
    npcs: Vec<PackPerson>,
    #[serde(default)]
    standing: Vec<Handle>,
    #[serde(default)]
    learn: Vec<(String, String)>,
}

impl Names {
    fn seat(self) -> SeatNames {
        let people = PeopleBook {
            lines: HashMap::new(),
            party: self.party,
            npcs: self.npcs,
        };
        let mut names = SeatNames::new(Language::Ru, self.ru, people);
        names.seeing(&self.standing);
        for (handle, name) in &self.learn {
            names.learn(handle, name);
        }
        names
    }
}

struct Args(Map<String, Value>);

impl Args {
    fn get<T: DeserializeOwned>(&self, name: &str) -> T {
        let value = self.0.get(name).cloned().unwrap_or(Value::Null);
        serde_json::from_value(value).unwrap_or_else(|e| fail(&format!("{name}: {e}")))
    }
}

/// Runs `views`.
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
        "formatOptions" => {
            let listing: Listing = a.get("result");
            let mut described: Option<HashSet<String>> = a.get("described");
            let text = view::format_options(
                &listing.options,
                listing.budget.as_ref(),
                listing.can_end_turn,
                described.as_mut(),
            );
            let mut described: Option<Vec<String>> = described.map(|d| d.into_iter().collect());
            if let Some(d) = described.as_mut() {
                d.sort();
            }
            json!({"text": text, "described": described})
        }
        "formatState" => json!(view::format_state(&a.get::<State>("state"))),
        "formatDmState" => json!(view::format_dm_state(&a.get::<State>("state"))),
        "formatSheet" => json!(view::format_sheet(&a.get::<Sheet>("sheet"))),
        "dmWorldLines" => json!(view::dm_world_lines(&a.get::<WorldDm>("world"))),
        "dayLine" => json!(view::day_line(&a.get::<WorldPlayer>("world"))),
        "caravanAt" => json!(view::caravan_at(&a.get::<WorldPlayer>("world"))),
        "mapLines" => json!(view::map_lines(&a.get::<WorldPlayer>("world"), form(&a),)),
        "reactingTo" => json!(view::reacting_to(&a.get::<String>("summary"))),
        "tellable" => {
            let mut deaths = view::Deaths::default();
            let batches: Vec<Vec<Event>> = a.get("batches");
            let told: Vec<Vec<u64>> = batches
                .iter()
                .map(|b| {
                    view::tellable(b, &mut deaths)
                        .into_iter()
                        .map(|e| e.seq)
                        .collect()
                })
                .collect();
            json!(told)
        }
        "customsTag" => json!(view::customs_tag(
            &a.get::<Option<Vec<String>>>("keeps").unwrap_or_default(),
            &a.get::<Option<Vec<String>>>("breaks").unwrap_or_default(),
        )),
        "offeredLine" => json!(view::offered_line(
            &a.get::<OfferedCard>("card"),
            a.get("n")
        )),
        "sheetRu" => json!(seat_views::sheet_ru(
            &a.get::<Sheet>("sheet"),
            &a.get::<Names>("names").seat()
        )),
        "stateRu" => json!(seat_views::state_ru(
            &a.get::<State>("state"),
            &a.get::<Names>("names").seat()
        )),
        "mapLinesRu" => json!(seat_views::map_lines_ru(
            &a.get::<WorldPlayer>("world"),
            &a.get::<Names>("names").seat(),
            form(&a),
        )),
        other => fail(&format!("no view {other}")),
    }
}

/// The TS's `form`, `"wide"` when left out.
fn form(a: &Args) -> view::MapForm {
    match a.get::<Option<String>>("form").as_deref() {
        Some("pane") => view::MapForm::Pane,
        None | Some("wide") => view::MapForm::Wide,
        Some(other) => fail(&format!("no map form {other}")),
    }
}

fn fail(why: &str) -> ! {
    eprintln!("xtask views: {why}");
    std::process::exit(1);
}
