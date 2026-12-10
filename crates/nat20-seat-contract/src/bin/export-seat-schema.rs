//! Prints the JSON Schema bundle of the seat, relay and admin messages to stdout; `npm run gen`
//! writes it to `generated/nat20-seat.schema.json` and its sha256 beside it.

use nat20_seat_contract::{Nat20Seat, RELAY_VERSION, WIRE_VERSION};

fn main() {
    let mut schema = schemars::schema_for!(Nat20Seat);
    schema.insert("title".into(), "Nat20Seat".into());
    schema.insert(
        "x-nat20-wires".into(),
        serde_json::json!({ "seat": WIRE_VERSION, "relay": RELAY_VERSION }),
    );
    println!(
        "{}",
        serde_json::to_string_pretty(&schema).expect("schema serializes")
    );
}
