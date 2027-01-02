//! The model's clerk (CON-90 part 3) on a scripted model, no network: his session reads
//! `prompts/clerk.md`, each turn ends on its tool, his own-words lines go into the book as he said
//! them, a line with a word his voice never uses is refused and said again, and a turn that fails
//! or picks a move off his list falls back to the book's clerk, so the book always closes.

use std::path::Path;
use std::sync::Arc;

use nat20_table::agents::clerk::ModelClerk;
use nat20_table::agents::clerk::OpenSession;
use nat20_table::arrivals::{Answer, Book, Lang, Pronoun, script};
use nat20_table::prompts::{PromptName, Prompts};
use nat20_table::responses::{CallEnd, CallItem, FakeTransport, ScriptedAnswer, SessionHandle};
use serde_json::{Value, json};

fn repo() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn call(name: &str, args: Value) -> ScriptedAnswer {
    let item = json!({"type": "function_call", "call_id": format!("c_{name}"), "name": name, "arguments": args.to_string()});
    ScriptedAnswer {
        events: vec![CallItem::Data(
            json!({"type": "response.completed", "response": {"output": [item]}}).to_string(),
        )],
        end: None,
    }
}

/// The last thing the table sent the model: its message's text, or the answer to its last call.
fn last(body: &Value) -> String {
    let item = body["input"].as_array().and_then(|a| a.last()).cloned();
    let item = item.unwrap_or_default();
    let parts = item["content"].as_array().into_iter().flatten();
    let message: String = parts.filter_map(|p| p["text"].as_str()).collect();
    if message.is_empty() {
        item["output"].as_str().unwrap_or_default().to_string()
    } else {
        message
    }
}

/// A model that does what each message asks: the first move listed, a line by `line`, and a plain
/// description.
fn model(line: impl Fn(&str) -> (String, &'static str) + Send + Sync + 'static) -> FakeTransport {
    FakeTransport::new(move |body, _| {
        let text = last(body);
        if text.contains("Call `choose`") {
            let first = text
                .lines()
                .skip_while(|l| !l.contains("Call `choose`"))
                .find_map(|l| l.strip_prefix("- "))
                .map(|l| l.split(':').take(2).collect::<Vec<_>>().join(":"))
                .unwrap_or_default();
            // `ask:name: ask for the name` → `ask:name`; `sign: …` → `sign`.
            let id = if first.starts_with("sign") {
                "sign".to_string()
            } else {
                first
            };
            match written_for(&id) {
                Some(answers) => call("choose", json!({"move": id, "answers": answers})),
                None => call("choose", json!({"move": id})),
            }
        } else if text.contains("Call `build`") {
            call(
                "build",
                json!({
                    "order": ["strength", "constitution", "dexterity", "wisdom", "charisma", "intelligence"],
                    "plus_2": "strength",
                    "plus_1": "constitution",
                    // The arms were chosen with the description: the build cannot change them.
                    "arms": "bow",
                    "because": {"order": "I stand in front and hold the line."},
                }),
            )
        } else if text.contains("Call `name`") {
            call("name", json!({"name": "Cornelius the Second"}))
        } else if text.contains("Call `pronoun`") {
            call("pronoun", json!({"pronoun": "she"}))
        } else if text.contains("call `describe`") {
            call(
                "describe",
                json!({"body": "Narrow in the shoulder.", "mark": "Salt in the hems.", "arms": "greatsword"}),
            )
        } else {
            let (said, kind) = line(&text);
            call("say", json!({"line": said, "kind": kind}))
        }
    })
}

/// The answers the scripted model writes with a field's question (decision 0147): good ones,
/// the fighter first.
fn written_for(id: &str) -> Option<Value> {
    Some(match id {
        "ask:name" => json!([{"text": "Ann"}, {"text": "Corwin Ash"}, {"text": "Old Peg"}]),
        "ask:pronoun" => json!([
            {"id": "she", "text": "She. Ask the ferry."},
            {"id": "he", "text": "He, on a good day."},
            {"id": "they", "text": "They. There is a lot of me."},
        ]),
        "ask:species" => json!([
            {"id": "goblin", "text": "Short, green, and nobody's fool."},
            {"id": "human", "text": "People. The usual sort."},
            {"id": "satyr", "text": "Hooves. I don't apologise."},
        ]),
        "ask:trade" => json!([
            {"id": "fighter", "text": "I stand where the trouble is."},
            {"id": "cleric", "text": "I pray, and it answers."},
            {"id": "wizard", "text": "I read things I shouldn't."},
            {"id": "barbarian", "text": "I get angry, usefully."},
        ]),
        "ask:origin" => json!([
            {"id": 3, "text": "I poled a ferry until it sank."},
            {"id": "1", "text": "I held a pike for somebody else's quarrel."},
            {"id": "7", "text": "I kept goats, badly."},
        ]),
        "ask:one_thing" => json!([
            {"id": "favour", "text": "I never forget a face."},
            {"id": "neutral", "text": "I hum when I walk."},
            {"id": "against", "text": "I owe a man in Saltmouth."},
        ]),
        _ => return None,
    })
}

fn clerk(transport: Arc<FakeTransport>) -> ModelClerk {
    let prompts = Prompts::from_files(&repo().join("prompts")).expect("the prompts");
    let mut config = ModelClerk::session_config(&prompts, "m", "medium");
    config.retry_delays_ms = [0, 0, 0];
    let open: OpenSession =
        Arc::new(move |c, tools| SessionHandle::open(c, transport.clone(), tools));
    ModelClerk::new(config, &open)
}

/// Own words for the name and the pronoun, after the trade's "but", for the past and for the one
/// thing, and a dictated
/// description; the rest by default (first written answers, nothing to a "but", "Sign.").
fn answers() -> Vec<(String, Answer)> {
    let words = |at: &str, w: &str| (at.to_string(), Answer::Words(w.into()));
    vec![
        words("name", "Call me Cornelius the Second, please."),
        words("pronoun", "She, on the ferry at least."),
        words("trade.but", "I'd rather be thanked in coin."),
        words("origin", "I was a ferryman's daughter."),
        words("one_thing", "I sing so that people cry."),
        ("that_you".into(), Answer::Pick(2)),
        words(
            "dictate",
            "Tall, and thin as a mast.\nA burn on the left hand.",
        ),
    ]
}

/// A whole visit: the book closes, his session read the clerk's prompt, and his own lines are in
/// the entry as he said them.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_models_clerk_keeps_a_whole_visit() {
    let book = Book::read(&repo()).expect("the book");
    let fake = Arc::new(model(|_| {
        ("Just as you say. The cats came with it.".into(), "favour")
    }));
    let mut clerk = clerk(fake.clone());
    let (lines, made) = tokio::time::timeout(
        std::time::Duration::from_secs(20),
        script(&book, Lang::En, &mut clerk, &answers()),
    )
    .await
    .expect("the visit ends")
    .expect("the book closes");
    let entry = made.entry.clone();
    let prompt = Prompts::from_files(&repo().join("prompts")).unwrap();
    let bodies = fake.bodies();
    assert!(!bodies.is_empty());
    assert_eq!(
        bodies[0]["instructions"],
        prompt.get(PromptName::Clerk).text
    );
    let tools: Vec<&str> = bodies[0]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap())
        .collect();
    assert_eq!(
        tools,
        ["choose", "name", "pronoun", "say", "describe", "build"]
    );
    // The name said in own words is the name he took out of them.
    assert_eq!(made.name, "Cornelius the Second");
    // How the story speaks of the hero, said in own words, is the word he took out of them.
    assert_eq!(made.pronoun, Some(Pronoun::She));
    assert!(entry.contains("She, on the ferry at least"), "{entry}");
    assert!(
        lines
            .iter()
            .any(|l| l == "\"Just as you say. The cats came with it.\""),
        "{lines:#?}"
    );
    assert!(
        lines.iter().any(|l| l.contains("Narrow in the shoulder.")),
        "{lines:#?}"
    );
    assert!(entry.contains("Tall, and thin as a mast."), "{entry}");
    assert!(entry.contains("The cats came with it."), "{entry}");
    assert!(entry.contains("I was a ferryman's daughter"), "{entry}");
    assert!(entry.contains("I sing so that people cry"), "{entry}");
    assert!(
        lines.last().is_some_and(|l| l.contains("Come back")),
        "{lines:#?}"
    );
    assert_eq!(clerk.fell_back, 0, "{lines:#?}");
    // The answers were his, written for this hero: the first of each was taken where the script
    // says nothing, the book holds its id, and the hero's own account its words.
    assert_eq!(made.species, "goblin");
    assert!(entry.contains("Short, green, and nobody's fool"), "{entry}");
    assert!(entry.contains("I stand where the trouble is"), "{entry}");
    let asked: Vec<String> = bodies.iter().map(last).collect();
    assert!(
        asked
            .iter()
            .any(|m| m.contains("the player took one of the answers you wrote: \"I stand where the trouble is.\" (the book writes fighter)")),
        "{asked:#?}"
    );
    // His build: a fighter (his first answer for the trade), Strength first, on the greatsword
    // he chose with the description from the trade's sets: the carried line names that set, and
    // the build's own word on arms changes nothing.
    assert_eq!(made.trade, "fighter");
    assert!(
        asked
            .iter()
            .any(|m| m.contains("call `describe`")
                && m.contains("greatsword (chain mail, greatsword)")),
        "{asked:#?}"
    );
    assert!(
        lines
            .iter()
            .any(|l| l == "Carries: chain mail, greatsword."),
        "{lines:#?}"
    );
    assert!(
        entry.contains("Carries: chain mail, greatsword."),
        "{entry}"
    );
    assert_eq!(made.picks.arms.as_deref(), Some("greatsword"));
    assert!(
        asked.iter().any(|m| m.contains("Call `build`")
            && m.contains("The arms are chosen already and stay: greatsword")),
        "{asked:#?}"
    );
    let fitted = nat20_table::made_hero::fitted(&made, "ann").expect("the build");
    assert!(fitted.refused.is_empty(), "{:?}", fitted.refused);
    assert_eq!(fitted.hero.ability_scores.strength, 15);
    assert_eq!(fitted.hero.ability_scores.intelligence, 8);
    clerk.close().await;
}

/// A line with a word his voice never uses is refused, and the line he says again is the one the
/// book keeps.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_never_word_is_refused_and_said_again() {
    let book = Book::read(&repo()).expect("the book");
    let fake = Arc::new(model(|text| {
        if text.contains("never use") {
            ("Noted. The river keeps its own count.".into(), "against")
        } else {
            ("Just as you say. A fair deal.".into(), "favour")
        }
    }));
    let mut clerk = clerk(fake.clone());
    let (lines, made) = tokio::time::timeout(
        std::time::Duration::from_secs(20),
        script(&book, Lang::En, &mut clerk, &answers()),
    )
    .await
    .expect("the visit ends")
    .expect("the book closes");
    let entry = made.entry.clone();
    assert!(lines.iter().all(|l| !l.contains("deal")), "{lines:#?}");
    assert!(entry.contains("The river keeps its own count."), "{entry}");
    let refusals = fake
        .bodies()
        .iter()
        .filter(|b| last(b).contains("\"deal\" is a word you never use"))
        .count();
    assert!(refusals >= 1);
    clerk.close().await;
}

/// A model that is down: every turn falls back to the book's clerk, and the book still closes.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_failing_model_falls_back_to_the_book() {
    let book = Book::read(&repo()).expect("the book");
    let fake = Arc::new(FakeTransport::new(|_, _| ScriptedAnswer {
        events: Vec::new(),
        end: Some(CallEnd::of(400, Some("bad_request"))),
    }));
    let mut clerk = clerk(fake);
    let (lines, made) = tokio::time::timeout(
        std::time::Duration::from_secs(20),
        script(&book, Lang::Ru, &mut clerk, &answers()),
    )
    .await
    .expect("the visit ends")
    .expect("the book closes");
    let entry = made.entry.clone();
    assert!(clerk.fell_back > 0);
    assert!(
        lines.last().is_some_and(|l| l.contains("Вернёшься")),
        "{lines:#?}"
    );
    assert!(!entry.is_empty());
    clerk.close().await;
}

/// His Russian lines put the full stop after the closing quote, as the book's do.
#[test]
fn a_russian_full_stop_goes_after_the_quote() {
    use nat20_table::arrivals::quoted;
    assert_eq!(quoted(Lang::Ru, "Так и запишем."), "«Так и запишем».");
    assert_eq!(quoted(Lang::Ru, "Кто ты?"), "«Кто ты?»");
    assert_eq!(quoted(Lang::Ru, "Ну..."), "«Ну...»");
    assert_eq!(quoted(Lang::En, "Noted."), "\"Noted.\"");
}

/// A script names a trade by its id, whatever the clerk wrote for the question: one of his four
/// (the cleric), one folded away in the book (the bard), and, by the book's own clerk, one on
/// the screen from the first (the fighter). A trade the book does not have is skipped and said,
/// and the visit goes on as if the script had said nothing there.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_script_names_a_trade_by_its_id() {
    use nat20_table::arrivals::ByTheBook;
    let book = Book::read(&repo()).expect("the book");
    let named = |id: &str| vec![("trade".to_string(), Answer::Written(id.into()))];
    for trade in ["cleric", "bard"] {
        let fake = Arc::new(model(|_| ("Just as you say.".into(), "favour")));
        let mut clerk = clerk(fake);
        let answers = named(trade);
        let played = script(&book, Lang::En, &mut clerk, &answers);
        let (lines, made) = tokio::time::timeout(std::time::Duration::from_secs(20), played)
            .await
            .expect("the visit ends")
            .expect("the book closes");
        assert_eq!(made.trade, trade, "{lines:#?}");
        assert!(
            !lines.iter().any(|l| l.contains("not on offer")),
            "{lines:#?}"
        );
    }
    let (_, made) = script(&book, Lang::En, &mut ByTheBook, &named("fighter"))
        .await
        .expect("the book closes");
    assert_eq!(made.trade, "fighter");
    let (lines, made) = script(&book, Lang::En, &mut ByTheBook, &named("plumber"))
        .await
        .expect("the book closes");
    let skipped = "(the script's answer at trade was not on offer; skipped)";
    assert!(lines.iter().any(|l| l == skipped), "{lines:#?}");
    let (_, unscripted) = script(&book, Lang::En, &mut ByTheBook, &[])
        .await
        .expect("the book closes");
    assert_eq!(
        made.trade, unscripted.trade,
        "a skipped answer leaves the list as it was"
    );
}

/// A script that never lets the book close is an error, not a visit.
#[tokio::test]
async fn a_script_that_loops_is_an_error() {
    use nat20_table::arrivals::ByTheBook;
    let book = Book::read(&repo()).expect("the book");
    let again: Vec<(String, Answer)> = (0..150)
        .map(|_| ("that_you".to_string(), Answer::Pick(3)))
        .collect();
    let looped = script(&book, Lang::En, &mut ByTheBook, &again).await;
    assert!(looped.is_err_and(|why| why.contains("did not close")));
}

/// A written origin's background is the hero's (design §4.8): every origin the book offers
/// builds on its own background with nothing refused.
#[tokio::test]
async fn a_written_origin_builds_on_its_background() {
    use nat20_table::arrivals::ByTheBook;
    let book = Book::read(&repo()).expect("the book");
    let mut seen = Vec::new();
    for pick in 1..=4 {
        let answers = vec![("origin".to_string(), Answer::Pick(pick))];
        let (_, made) = script(&book, Lang::En, &mut ByTheBook, &answers)
            .await
            .expect("the book closes");
        let fitted = nat20_table::made_hero::fitted(&made, "hero").expect("fitted");
        assert!(fitted.refused.is_empty(), "{:?}", fitted.refused);
        if let Some(bg) = &made.background {
            assert_eq!(
                fitted.hero.background,
                format!("nat20_core::background.{bg}")
            );
        }
        seen.push(made.background.clone());
    }
    assert!(seen.iter().flatten().any(|bg| bg != "soldier"), "{seen:?}");
}
