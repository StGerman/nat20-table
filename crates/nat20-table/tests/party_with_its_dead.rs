//! API-122: a saved party keeps its dead, and the Mill opens with the three who arrive (prologue
//! party design §10 Decision 6). The engine saves a companion dead and builds her in no later
//! scene; the table asks it whose seats are empty and seats nobody there, neither a player nor a
//! name. No model.

use std::path::Path;

use nat20_api_server::Server;
use nat20_seat_contract::Language;
use nat20_table::live;
use nat20_table::roster::{Party, PartyChoice};
use serde_json::{Value, json};

/// The Mill's party as the engine saves it once `fell` has died in the first scene.
fn saved_with_its_dead(cast: &live::Cast, fell: &str) -> Value {
    let mut server = Server::with_data_dir(cast.dir.clone());
    let mut n = 0;
    let mut call = |mut request: Value| -> Value {
        n += 1;
        request["v"] = json!(1);
        request["id"] = json!(format!("d-{n}"));
        request["viewer"] = json!("dm");
        let response: Value =
            serde_json::from_str(&server.handle_line(&request.to_string())).unwrap();
        assert_eq!(response["ok"], true, "{request}: {response}");
        response
    };
    let first = cast.pack.adventure.scenes[0].id.clone();
    call(json!({ "cmd": "new_session" }));
    call(json!({ "cmd": "load_scene", "scene_id": first }));
    let alive = call(json!({ "cmd": "save_roster" }))["result"]["roster"].clone();
    // The engine's own way to a body: a session left in the middle goes on with its dead.
    let resume = json!({ "flags": [], "dead": [fell] });
    call(json!({ "cmd": "new_session", "roster": alive, "resume": resume }));
    call(json!({ "cmd": "load_scene", "scene_id": first }));
    call(json!({ "cmd": "save_roster" }))["result"]["roster"].clone()
}

/// The dead of a table that plays in English.
fn en(dead: &[String]) -> (&[String], Language) {
    (dead, Language::En)
}

fn rosters(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("nat20-dead-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_mill_opens_with_the_three_who_arrive() {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let whole = live::cast(&repo, "the_silent_mill", true).expect("the cast");
    let human = whole.human.clone().expect("a human's seat").0;
    let fell = whole.ai[0].0.0.clone();
    let name = whole.seat_names()[&fell].clone();
    assert!(whole.pack.text.contains(&name), "{name} is in the party");

    let roster = saved_with_its_dead(&whole, &fell);
    let entry = |handle: &str| {
        let characters = roster["characters"].as_array().unwrap();
        let found = characters.iter().find(|c| c["handle"] == handle);
        found
            .unwrap_or_else(|| panic!("{handle} is kept: {roster}"))
            .clone()
    };
    assert_eq!(entry(&fell)["dead"], true, "{roster}");
    assert!(
        entry(&human).get("dead").is_none(),
        "the living say nothing"
    );

    let dir = rosters("mill");
    std::fs::write(dir.join("three.json"), roster.to_string()).unwrap();
    let party = Party::open(&dir, "three", PartyChoice::Continue).expect("the party");
    assert_eq!(party.dead(), std::slice::from_ref(&fell));

    // The engine builds the dead in no scene, so their seat is empty.
    let empty = live::check_party(&whole, &party).await.expect("it starts");
    assert_eq!(empty, std::slice::from_ref(&fell));

    // Nobody sits there: neither a player nor a name, and the Narrator's party is three.
    let three = live::cast_without(&repo, "the_silent_mill", true, None, en(&empty));
    let three = three.expect("three");
    assert_eq!(three.ai.len(), whole.ai.len() - 1);
    assert!(three.ai.iter().all(|(h, _, _)| h.0 != fell));
    assert!(!three.seat_names().contains_key(&fell));
    assert!(three.pack.adventure.party.iter().all(|p| p.handle != fell));
    assert_eq!(three.pack.adventure.party.len(), 3);
    assert_eq!(three.human, whole.human);
    // The lore still names the whole company, so the party block is where she is gone from,
    // and the Narrator is told so at every opening.
    let party_block = |cast: &live::Cast| {
        let from = cast
            .pack
            .text
            .find("## The party")
            .expect("the party block");
        let to = cast
            .pack
            .text
            .find("## The adventure")
            .expect("the adventure");
        cast.pack.text[from..to].to_owned()
    };
    assert!(party_block(&whole).contains(&name));
    assert!(
        !party_block(&three).contains(&name),
        "no {name} in the party"
    );
    let told = three.fallen_line.as_deref().expect("the Narrator is told");
    assert!(
        told.starts_with(&format!("{name} died before this story began")),
        "{told}"
    );
    assert_eq!(whole.fallen_line, None);

    // The human's own character dead: one plain line, and no table.
    let own_seat = std::slice::from_ref(&human);
    let refused = |language| {
        let dead = (own_seat, language);
        let refused = live::cast_without(&repo, "the_silent_mill", true, None, dead);
        refused.err().expect("refused")
    };
    let own = &whole.seat_names()[&human];
    let why = refused(Language::En);
    assert!(
        why.starts_with(&format!("{own} is dead, and {own} was your character")),
        "{why}"
    );
    // In the run's language, and on «ты».
    let why = refused(Language::Ru);
    assert!(
        why.starts_with(&format!("{own}: этого персонажа больше нет в живых")),
        "{why}"
    );
    assert!(why.contains("он был твоим"), "{why}");
    // With nobody at that seat it is one more empty seat.
    let ai = live::cast_without(&repo, "the_silent_mill", false, None, en(own_seat));
    let ai = ai.expect("an all-AI table");
    assert!(ai.ai.iter().all(|(h, _, _)| h.0 != human));

    // A story opened again has the seats its save names, whoever has died since it began.
    let seated: std::collections::BTreeMap<String, Value> = whole
        .ai
        .iter()
        .filter(|(h, _, _)| h.0 != fell)
        .map(|(h, _, _)| (h.0.clone(), json!({})))
        .chain([("dm".to_string(), json!({})), (human, json!({}))])
        .collect();
    assert_eq!(whole.empty_in(&seated), [fell]);
    assert!(three.empty_in(&seated).is_empty());
    let _ = std::fs::remove_dir_all(&dir);
}
