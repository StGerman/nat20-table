//! `nat20-dev clerk`: one visit to the arrivals book with the model's clerk and a fixed set of
//! answers, no phone and no seat (CON-90 exit row 7: on own words the model's clerk keeps his
//! voice rules, checked on a live run smaller than the exit run). The calls go out with
//! `NAT20_CHATGPT_TOKEN_FILE`; the visit is printed for a person to read.

use std::path::Path;
use std::sync::Arc;

use nat20_api_server::template::Fitted;
use nat20_table::agents::clerk::ModelClerk;
use nat20_table::agents::clerk::OpenSession;
use nat20_table::arrivals::{Answer, Book, Lang, Made, script};
use nat20_table::live::MODEL;
use nat20_table::made_hero::fitted;
use nat20_table::prompts::Prompts;
use nat20_table::responses::{DirectTransport, SessionHandle, SharedTransport};

/// The fixed answers in English, as `<moment>: <answer>` lines (moments as
/// [`nat20_table::arrivals::Visit::moment`] names them): own words after the trade's "but", for
/// the past, for the one thing, an objection in own words to his line on it, and a dictated
/// description; the rest by default.
pub const ANSWERS_EN: &str = "trade.but: I'd rather be thanked in coin.
origin: I was a ferryman's daughter.
one_thing: I sing so that people cry.
one_thing.but: Only at funerals.
that_you: 2
dictate: Tall, and thin as a mast.\\nA burn on the left hand.
";

/// The same in Russian.
pub const ANSWERS_RU: &str = "trade.but: Лучше бы спасибо монетой.
origin: Я была дочерью перевозчика.
one_thing: Я пою так, что люди плачут.
one_thing.but: Только на похоронах.
that_you: 2
dictate: Высокая, худая, как мачта.\\nОжог на левой руке.
";

/// One answer per line, `<moment>: <answer>`: a number picks that offer, `=<id>` the written
/// answer of that id wherever it stands (`trade: =cleric`; his own answers differ at every
/// visit, so a number does not name a trade), anything else is own words (`\\n` inside a line
/// splits dictated lines). A line with no moment is refused.
pub fn parse_answers(text: &str) -> Result<Vec<(String, Answer)>, String> {
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|l| {
            let (at, answer) = l
                .split_once(':')
                .ok_or_else(|| format!("\"{l}\": expected <moment>: <answer>"))?;
            let answer = answer.trim();
            let answer = match (answer.parse::<usize>(), answer.strip_prefix('=')) {
                (Ok(n), _) => Answer::Pick(n),
                (_, Some(id)) => Answer::Written(id.trim().to_string()),
                _ => Answer::Words(answer.replace("\\n", "\n")),
            };
            Ok((at.trim().to_string(), answer))
        })
        .collect()
}

/// Plays the visit and his build: its lines, what the book made, the hero fitted to his picks
/// (exit row 11), and how many of his turns fell back to the book.
pub async fn visit(
    repo: &Path,
    lang: Lang,
    answers: &[(String, Answer)],
    token_file: &Path,
    effort: &str,
) -> Result<(Vec<String>, Made, Fitted, u32), String> {
    let book = Book::read(repo)?;
    let prompts = Prompts::from_files(&repo.join("prompts"))?;
    let transport: SharedTransport = Arc::new(DirectTransport::new(token_file)?);
    let open: OpenSession =
        Arc::new(move |c, tools| SessionHandle::open(c, transport.clone(), tools));
    let config = ModelClerk::session_config(&prompts, MODEL, effort);
    let mut clerk = ModelClerk::new(config, &open);
    let played = script(&book, lang, &mut clerk, answers).await;
    clerk.close().await;
    let (lines, made) = played?;
    let fitted = fitted(&made, "made_hero")?;
    Ok((lines, made, fitted, clerk.fell_back))
}

/// The fitted hero as a person reads it: his picks with their reasons, what the sheet got, and
/// each pick code refused.
pub fn sheet_lines(made: &Made, fitted: &Fitted) -> Vec<String> {
    let h = &fitted.hero;
    let s = &h.ability_scores;
    let mut out = vec![
        format!("{} ({}, {})", h.name, made.species, made.trade),
        format!(
            "scores: str {} dex {} con {} int {} wis {} cha {}; +2 {:?}, +1 {:?}",
            s.strength,
            s.dexterity,
            s.constitution,
            s.intelligence,
            s.wisdom,
            s.charisma,
            s.plus_2,
            s.plus_1
        ),
        format!("skills: {:?}", h.skills),
    ];
    for c in &h.choices {
        out.push(format!("{}: {}", c.prompt_id, c.picks.join(", ")));
    }
    let carried: Vec<&str> = h.equipment.iter().map(|i| i.item.as_str()).collect();
    out.push(format!("carries: {}", carried.join(", ")));
    for (key, why) in &made.picks.because {
        out.push(format!("because {key}: {why}"));
    }
    for r in &fitted.refused {
        out.push(format!("refused, the template's taken: {r}"));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn answers_are_numbers_ids_or_words_at_a_moment() {
        assert_eq!(
            parse_answers("name: 1\ntrade: =cleric\n\n origin : Own words \ndictate: A\\nB")
                .unwrap(),
            vec![
                ("name".to_string(), Answer::Pick(1)),
                ("trade".to_string(), Answer::Written("cleric".into())),
                ("origin".to_string(), Answer::Words("Own words".into())),
                ("dictate".to_string(), Answer::Words("A\nB".into())),
            ]
        );
        assert!(parse_answers("no moment").is_err());
        assert_eq!(parse_answers(ANSWERS_EN).unwrap().len(), 6);
        assert_eq!(parse_answers(ANSWERS_RU).unwrap().len(), 6);
    }
}
