//! The visit's form check (CON-90, own-hero design §4.1 to §4.6, exit row 4's table half): "Sign."
//! is never offered while one of the seven fields is empty, whatever the order; a struck
//! observation is absent from the entry; the species word and the carried line cannot be changed
//! by own words. No model: his own lines are fixed strings here.

use std::path::Path;

use nat20_table::arrivals::{
    Answered, Book, Field, Kind, Lang, Move, Pronoun, Visit, plain_pronoun,
};

fn book() -> Book {
    Book::read(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")).expect("the book")
}

fn carries() -> Vec<String> {
    vec!["a staff".into(), "a book".into(), "two knives".into()]
}

/// "Sign." is on offer, to the player or to his turn.
fn sign_open(v: &Visit) -> bool {
    v.offers().iter().any(|o| o.move_ == Move::Sign) || v.clerk_moves().contains(&Move::Sign)
}

/// Answers the field he asks with the first written offer and lets any "but" stand.
fn fill(v: &mut Visit, field: Field) {
    v.play(Move::Ask(field)).expect("ask");
    assert!(!sign_open(v), "Sign. offered while asking {field:?}");
    if field == Field::Description {
        v.describe(["Slight, dry.", "Ink on the fingers."], &carries())
            .unwrap();
        assert!(!sign_open(v));
        v.play(Move::ThatsMe).unwrap();
        return;
    }
    let first = v.offers()[0].move_.clone();
    v.play(first).expect("a written answer");
    if v.offers().iter().any(|o| o.move_ == Move::SayNothing) {
        if field != Field::Description {
            assert!(!v.form_filled() || !sign_open(v));
        }
        v.play(Move::SayNothing).unwrap();
    }
}

fn permutations(items: &[Field]) -> Vec<Vec<Field>> {
    if items.len() <= 1 {
        return vec![items.to_vec()];
    }
    let mut all = Vec::new();
    for i in 0..items.len() {
        let mut rest = items.to_vec();
        let head = rest.remove(i);
        for mut tail in permutations(&rest) {
            tail.insert(0, head);
            all.push(tail);
        }
    }
    all
}

#[test]
fn sign_is_never_offered_while_a_field_is_empty_whatever_the_order() {
    let b = book();
    for lang in [Lang::En, Lang::Ru] {
        for order in permutations(&Field::ALL) {
            let mut v = Visit::open(&b, lang);
            let mut wanted = order.clone();
            while !wanted.is_empty() {
                assert!(
                    !sign_open(&v),
                    "{order:?}: Sign. with {:?} empty",
                    v.empty_fields()
                );
                // He asks only what he may: an empty field, the description once he knows what
                // the hero is and does. A field the name filled (the pronoun) is skipped.
                let asks = v.clerk_moves();
                let Some(pos) = wanted.iter().position(|f| asks.contains(&Move::Ask(*f))) else {
                    wanted.retain(|f| v.field(*f).is_none());
                    assert!(!wanted.is_empty(), "{order:?}: stuck");
                    continue;
                };
                let field = wanted.remove(pos);
                fill(&mut v, field);
                wanted.retain(|f| v.field(*f).is_none());
            }
            assert!(v.form_filled(), "{order:?}");
            assert!(sign_open(&v), "{order:?}: the form is filled");
        }
    }
}

#[test]
fn sign_is_refused_while_a_field_is_empty() {
    let b = book();
    let mut v = Visit::open(&b, Lang::En);
    for field in [Field::Name, Field::Species, Field::Trade, Field::Origin] {
        fill(&mut v, field);
    }
    assert!(v.play(Move::Sign).is_err());
    assert_eq!(v.empty_fields(), [Field::OneThing, Field::Description]);
}

fn whole_visit(b: &Book, lang: Lang) -> Visit<'_> {
    let mut v = Visit::open(b, lang);
    for field in [
        Field::Name,
        Field::Species,
        Field::Trade,
        Field::Origin,
        Field::OneThing,
    ] {
        fill(&mut v, field);
    }
    fill(&mut v, Field::Description);
    v.play(Move::Sign).unwrap();
    v
}

#[test]
fn a_struck_observation_is_absent_from_the_entry() {
    let b = book();
    let mut v = whole_visit(&b, Lang::En);
    v.play(Move::ReadFirst).unwrap();
    let strikes: Vec<Move> = v
        .offers()
        .into_iter()
        .map(|o| o.move_)
        .filter(|m| matches!(m, Move::Strike(_)))
        .collect();
    assert!(strikes.len() >= 2, "{strikes:?}");
    let gone = v.observations()[1].text.clone();
    let kept = v.observations()[0].text.clone();
    v.play(Move::Strike(1)).unwrap();
    // One strike only: after it, "Sign." alone.
    assert_eq!(
        v.offers().into_iter().map(|o| o.move_).collect::<Vec<_>>(),
        [Move::Sign]
    );
    v.play(Move::Sign).unwrap();
    assert!(v.closed());
    let look = v.look();
    assert!(!look.contains(&gone), "{look}");
    assert!(look.contains(&kept), "{look}");
}

#[test]
fn whoever_signs_unread_keeps_every_line() {
    let b = book();
    let mut v = whole_visit(&b, Lang::En);
    let all: Vec<String> = v.observations().iter().map(|o| o.text.clone()).collect();
    v.play(Move::Sign).unwrap();
    assert!(v.play(Move::Strike(0)).is_err());
    let look = v.look();
    for line in all {
        assert!(look.contains(&line), "{line} missing from {look}");
    }
}

#[test]
fn own_words_cannot_change_the_species_word_or_what_is_carried() {
    let b = book();
    let mut v = Visit::open(&b, Lang::En);
    for field in [Field::Name, Field::Species, Field::Trade] {
        fill(&mut v, field);
    }
    v.play(Move::Ask(Field::Description)).unwrap();
    v.describe(["Slight, dry.", "Ink on the fingers."], &carries())
        .unwrap();
    v.play(Move::WriteIt).unwrap();
    v.dictate(["Human, tall, with a greatsword.", "Carries: a magic sword."])
        .unwrap();
    let lines = v.description_lines();
    // The first offered species is the human; the word stands first, by code.
    assert!(lines[0].starts_with("Human. "), "{lines:?}");
    assert_eq!(lines[2], "Carries: a staff, a book, two knives.");
    assert_eq!(lines.len(), 3);
}

#[test]
fn a_name_that_makes_the_pronoun_plain_gets_his_joke_and_a_way_to_correct_him() {
    let b = book();
    let mut v = Visit::open(&b, Lang::Ru);
    v.play(Move::Ask(Field::Name)).unwrap();
    let said = v.play(Move::Written("ann".into())).unwrap();
    assert!(said.iter().any(|s| s.contains("Анна Вторая")), "{said:?}");
    assert!(said.iter().any(|s| s.contains("как первую")), "{said:?}");
    assert_eq!(v.field(Field::Pronoun), Some("she"));
    let offers: Vec<Move> = v.offers().into_iter().map(|o| o.move_).collect();
    assert!(
        offers.contains(&Move::CorrectHim(Pronoun::He)),
        "{offers:?}"
    );
    assert!(
        !offers.contains(&Move::CorrectHim(Pronoun::They)),
        "{offers:?}"
    );
    v.play(Move::CorrectHim(Pronoun::He)).unwrap();
    assert_eq!(v.field(Field::Pronoun), Some("he"));
    // His objection to the namesake is still offered, now in the masculine.
    let objection = v
        .offers()
        .into_iter()
        .find(|o| o.move_ == Move::Object)
        .expect("the objection");
    assert!(
        objection.says.contains("того, первого"),
        "{}",
        objection.says
    );
}

#[test]
fn a_name_in_own_words_waits_for_him_to_take_the_name_out() {
    let b = book();
    let mut v = Visit::open(&b, Lang::En);
    v.play(Move::Ask(Field::Name)).unwrap();
    v.own_words("Call me Cornelius the Second, please.")
        .unwrap();
    assert_eq!(v.naming(), Some("Call me Cornelius the Second, please."));
    assert!(v.offers().is_empty());
    assert_eq!(v.page().asking.as_deref(), Some("name"));
    v.write_name("Cornelius the Second").unwrap();
    assert_eq!(v.naming(), None);
    assert_eq!(v.field(Field::Name), Some("Cornelius the Second"));
    assert!(
        v.said().iter().any(|s| s.contains("Cornelius the Second")),
        "{:?}",
        v.said()
    );
    // The hero's own account keeps the words as they were said.
    assert_eq!(
        v.own_account().last().map(String::as_str),
        Some("Call me Cornelius the Second, please.")
    );
    assert!(v.write_name("Again").is_err());
}

#[test]
fn an_empty_name_keeps_the_words_as_said() {
    let b = book();
    let mut v = Visit::open(&b, Lang::En);
    v.play(Move::Ask(Field::Name)).unwrap();
    v.own_words("Cornelius").unwrap();
    v.write_name("  ").unwrap();
    assert_eq!(v.field(Field::Name), Some("Cornelius"));
}

#[test]
fn own_words_wait_for_his_line_and_a_but_opens_the_objection_offers() {
    let b = book();
    let mut v = Visit::open(&b, Lang::En);
    fill(&mut v, Field::Name);
    v.play(Move::Ask(Field::OneThing)).unwrap();
    v.own_words("I sing so that people cry.").unwrap();
    assert_eq!(v.clerk_moves(), [Move::OwnLine]);
    assert!(v.offers().is_empty());
    v.own_line(
        "\"Just as you say.\" He writes. \"They cry at the price too.\"",
        Kind::Favour,
    )
    .unwrap();
    let offers: Vec<Move> = v.offers().into_iter().map(|o| o.move_).collect();
    // Own words have no written objection: own words again, or nothing.
    assert_eq!(offers, [Move::OwnWords, Move::SayNothing]);
    v.play(Move::SayNothing).unwrap();
    assert_eq!(v.field(Field::OneThing), Some("I sing so that people cry."));
    assert_eq!(v.observations().len(), 2);
}

#[test]
fn a_neutral_answer_is_noted_and_nothing_added() {
    let b = book();
    let mut v = Visit::open(&b, Lang::En);
    v.play(Move::Ask(Field::Species)).unwrap();
    let said = v.play(Move::Written("human".into())).unwrap();
    assert_eq!(said, ["\"Human. Noted.\""]);
    assert!(v.observations().is_empty());
    assert!(v.offers().is_empty(), "no but, so no objection offers");
}

#[test]
fn his_own_questions_go_to_the_trade_they_fit_before_the_description() {
    let b = book();
    let mut v = Visit::open(&b, Lang::En);
    assert!(!v.clerk_moves().iter().any(|m| matches!(m, Move::AskOwn(_))));
    v.play(Move::Ask(Field::Trade)).unwrap();
    v.play(Move::Written("wizard".into())).unwrap();
    v.play(Move::SayNothing).unwrap();
    assert!(
        v.clerk_moves()
            .contains(&Move::AskOwn("wizard_words".into()))
    );
    assert!(v.play(Move::AskOwn("fighter_hands".into())).is_err());
    v.play(Move::AskOwn("wizard_words".into())).unwrap();
    let said = v.play(Move::Written("burn".into())).unwrap();
    assert_eq!(said, ["\"Burn. Then the barn stays in the book.\""]);
    assert_eq!(v.picks()["wizard_words"], "burn");
    assert!(!v.clerk_moves().iter().any(|m| matches!(m, Move::AskOwn(_))));
}

#[test]
fn someone_less_common_unfolds_the_other_eight() {
    let b = book();
    let mut v = Visit::open(&b, Lang::En);
    v.play(Move::Ask(Field::Species)).unwrap();
    let first: Vec<Move> = v.offers().into_iter().map(|o| o.move_).collect();
    // Five, and the unfolding: what the hero is is never own words (an id the build uses).
    assert_eq!(first.len(), 5 + 1, "{first:?}");
    assert!(v.own_words("I am a goblin.").is_err());
    assert!(v.play(Move::Written("goblin".into())).is_err());
    v.play(Move::More).unwrap();
    assert_eq!(v.offers().len(), 13);
    v.play(Move::Written("goblin".into())).unwrap();
    assert_eq!(v.field(Field::Species), Some("goblin"));
}

/// The book with every trade it has lines for, whatever the writers' content can build yet.
fn whole_book() -> Book {
    Book::whole(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")).expect("the book")
}

/// The trades the offers name, in their order, and whether the last offer unfolds the rest.
fn trades_offered(v: &Visit<'_>) -> (Vec<String>, bool) {
    let offers = v.offers();
    let ids = offers
        .iter()
        .filter_map(|o| match &o.move_ {
            Move::Written(id) => Some(id.clone()),
            _ => None,
        })
        .collect();
    (ids, offers.last().is_some_and(|o| o.move_ == Move::More))
}

/// Four trades and "None of these.", which brings the other eight, the four after them; a trade
/// with no template yet is not in the book, and with none folded away nothing unfolds.
#[test]
fn none_of_these_unfolds_the_other_eight_trades() {
    let b = whole_book();
    let mut v = Visit::open(&b, Lang::En);
    v.play(Move::Ask(Field::Trade)).unwrap();
    let four = ["fighter", "cleric", "wizard", "barbarian"];
    assert_eq!(trades_offered(&v), (four.map(str::to_owned).into(), true));
    assert_eq!(v.offers()[4].says, "None of these.");
    assert!(v.play(Move::Written("bard".into())).is_err());
    v.play(Move::More).unwrap();
    let (all, folded) = trades_offered(&v);
    assert_eq!(all.len(), 12);
    assert_eq!(all[0], "bard");
    assert_eq!(all[8..], four);
    assert!(!folded);
    v.play(Move::Written("bard".into())).unwrap();
    assert_eq!(v.field(Field::Trade), Some("bard"));

    let b = book();
    let mut v = Visit::open(&b, Lang::En);
    v.play(Move::Ask(Field::Trade)).unwrap();
    let present = nat20_api_server::template::present();
    let (ids, folded) = trades_offered(&v);
    assert_eq!(folded, present.len() > 4);
    assert!(ids.iter().all(|id| present.contains(&id.as_str())));
}

/// His four answers name four trades that suit the hero; the rest come after "None of these.",
/// those he did not offer first.
#[test]
fn his_four_trades_unfold_into_the_ones_he_did_not_offer() {
    let b = whole_book();
    let mut v = Visit::open(&b, Lang::En);
    v.play(Move::Ask(Field::Trade)).unwrap();
    assert_eq!(v.answers_wanted(Field::Trade), 4);
    assert_eq!(v.answer_ids(Field::Trade).len(), 12);
    assert!(v.offer(&[
        his(Some("bard"), "I sing at weddings. I was asked once."),
        his(Some("rogue"), "Doors like me."),
        his(Some("wizard"), "I read what I shouldn't have."),
        his(Some("monk"), "I swept a yard for nine years."),
    ]));
    assert_eq!(v.offers().len(), 5);
    v.play(Move::More).unwrap();
    let (all, folded) = trades_offered(&v);
    assert_eq!((all.len(), folded), (12, false));
    assert!(!all[..8].iter().any(|t| t == "bard" || t == "wizard"));
}

/// A visit whose hero is a Paladin and a human, with nothing asked about the word yet.
fn paladin(b: &Book) -> Visit<'_> {
    let mut v = Visit::open(b, Lang::En);
    v.play(Move::Ask(Field::Species)).unwrap();
    v.play(Move::Written("human".into())).unwrap();
    v.play(Move::Ask(Field::Trade)).unwrap();
    v.play(Move::More).unwrap();
    v.play(Move::Written("paladin".into())).unwrap();
    v.play(Move::SayNothing).unwrap();
    v
}

/// He promised to copy the word out, so he asks a Paladin for it next, and
/// the hero keeps it as said (decision 0151). A word kept back, or refused, is no oath.
#[test]
fn a_paladin_is_asked_for_the_word_they_gave() {
    let b = whole_book();
    let ask = Move::AskOwn("paladin_word".into());
    let mut v = paladin(&b);
    assert_eq!(
        v.clerk_moves(),
        std::slice::from_ref(&ask),
        "at once, and nothing else"
    );
    assert!(v.play(Move::Ask(Field::Description)).is_err());
    assert_eq!(v.oath(), None);
    v.play(ask.clone()).unwrap();
    v.play(Move::Written("the_end".into())).unwrap();
    assert_eq!(v.oath().as_deref(), Some("What I start, I see to the end."));
    assert!(v.clerk_moves().contains(&Move::Ask(Field::Description)));

    let said = |words: &str, kind: Kind| {
        let mut v = paladin(&b);
        v.play(ask.clone()).unwrap();
        v.own_words(words).unwrap();
        v.own_line("\"Copied.\"", kind).unwrap();
        v.oath()
    };
    let word = "Nobody drowns on my watch.";
    assert_eq!(said(word, Kind::Favour).as_deref(), Some(word));
    assert_eq!(said("None of your business.", Kind::Neutral), None);

    let mut v = paladin(&b);
    v.play(ask).unwrap();
    v.play(Move::Written("unsaid".into())).unwrap();
    assert_eq!(v.oath(), None);
    // Another trade after all: the word goes with the Paladin.
    let mut v = paladin(&b);
    v.play(Move::AskOwn("paladin_word".into())).unwrap();
    v.play(Move::Written("the_weak".into())).unwrap();
    v.play(Move::Ask(Field::Trade)).unwrap();
    v.play(Move::Written("cleric".into())).unwrap();
    assert_eq!(v.oath(), None);
}

/// Figures go by look, not by trade (New trades rule H0).
#[test]
fn a_paladin_is_drawn_as_a_fighter() {
    let b = whole_book();
    let mut v = paladin(&b);
    v.play(Move::Ask(Field::Pronoun)).unwrap();
    v.play(Move::Written("she".into())).unwrap();
    let doodle = v.page().doodle.expect("a doodle");
    assert_eq!(doodle.light, "heroes/light/human-she-fighter.webp");
}

#[test]
fn the_trade_takes_no_own_words() {
    let b = book();
    let mut v = Visit::open(&b, Lang::En);
    v.play(Move::Ask(Field::Trade)).unwrap();
    assert!(!v.offers().iter().any(|o| o.move_ == Move::OwnWords));
    assert!(v.own_words("Sellsword.").is_err());
    assert_eq!(v.field(Field::Trade), None);
}

#[test]
fn the_pronoun_in_own_words_is_his_to_take_out_of_them() {
    let b = book();
    let mut v = Visit::open(&b, Lang::En);
    v.play(Move::Ask(Field::Pronoun)).unwrap();
    assert!(v.offers().iter().any(|o| o.move_ == Move::OwnWords));
    v.own_words("She, mostly. Ask at the ferry.").unwrap();
    // The book holds nothing until he has taken the word out of the words.
    assert_eq!(v.field(Field::Pronoun), None);
    assert_eq!(v.pronoun_said(), Some("She, mostly. Ask at the ferry."));
    assert_eq!(v.page().asking.as_deref(), Some("pronoun"));
    assert!(v.offers().is_empty());
    let said = v.said().len();
    v.write_pronoun(plain_pronoun("She, mostly. Ask at the ferry."))
        .unwrap();
    assert_eq!(v.pronoun(), Some(Pronoun::She));
    assert_eq!(v.field(Field::Pronoun), Some("she"));
    // The page keeps the book's short word; the words said are the hero's own account.
    let page = v.page();
    let written = page.fields.iter().find(|f| f.field == "pronoun").unwrap();
    assert_eq!(written.written.as_deref(), Some("She."));
    assert!(
        v.own_account()
            .iter()
            .any(|a| a == "She, mostly. Ask at the ferry.")
    );
    assert_eq!(&v.said()[said..], ["\"Just as you say.\""]);
    assert!(v.write_pronoun(Some(Pronoun::He)).is_err());
}

#[test]
fn own_words_that_name_no_pronoun_are_noted_and_he_asks_again() {
    let b = book();
    let mut v = Visit::open(&b, Lang::Ru);
    v.play(Move::Ask(Field::Pronoun)).unwrap();
    let offers = v.offers();
    v.own_words("Как хочешь, писарь.").unwrap();
    let said = v.said().len();
    v.write_pronoun(plain_pronoun("Как хочешь, писарь."))
        .unwrap();
    assert_eq!(v.field(Field::Pronoun), None);
    assert_eq!(v.pronoun_said(), None);
    assert_eq!(
        &v.said()[said..],
        ["«Записано».", "«А для рассказа пишу „он“ или „она“?»"]
    );
    // The question stands as it was, answers and all, and the words are not lost.
    assert_eq!(v.offers(), offers);
    assert!(v.own_account().iter().any(|a| a == "Как хочешь, писарь."));
    // A Russian run has no "they": the word is noted like any other.
    v.own_words("They.").unwrap();
    v.write_pronoun(plain_pronoun("They.")).unwrap();
    assert_eq!(v.field(Field::Pronoun), None);
    v.own_words("Я она.").unwrap();
    v.write_pronoun(plain_pronoun("Я она.")).unwrap();
    assert_eq!(v.pronoun(), Some(Pronoun::She));
}

#[test]
fn a_pronoun_is_plain_only_when_one_word_for_it_stands_in_the_words() {
    assert_eq!(plain_pronoun("Call me he."), Some(Pronoun::He));
    assert_eq!(plain_pronoun("Она, и никак иначе"), Some(Pronoun::She));
    assert_eq!(
        plain_pronoun("They, if you must; them on a bad day."),
        Some(Pronoun::They)
    );
    assert_eq!(plain_pronoun("He or she, whichever."), None);
    assert_eq!(plain_pronoun("The one in the hat."), None);
    // A word only counts whole: "there" holds no "her".
    assert_eq!(plain_pronoun("Over there."), None);
}

#[test]
fn his_answer_to_a_written_objection_is_an_observation_to_strike() {
    let b = book();
    let mut v = Visit::open(&b, Lang::En);
    v.play(Move::Ask(Field::OneThing)).unwrap();
    v.play(Move::Written("sing_cry".into())).unwrap();
    let said = v.play(Move::Object).unwrap();
    assert_eq!(v.observations().len(), 2);
    assert_eq!(v.observations()[1].text, said[0]);
}

#[test]
fn no_write_offers_the_marks_and_a_dictated_claim_waits_for_his_line() {
    let b = book();
    let mut v = Visit::open(&b, Lang::En);
    for field in [Field::Species, Field::Trade] {
        fill(&mut v, field);
    }
    v.play(Move::Ask(Field::Description)).unwrap();
    v.describe(["Slight, dry.", "Ink on the fingers."], &carries())
        .unwrap();
    v.play(Move::WriteIt).unwrap();
    let offers: Vec<Move> = v.offers().into_iter().map(|o| o.move_).collect();
    assert!(offers.contains(&Move::Written("mole".into())), "{offers:?}");
    assert!(offers.contains(&Move::OwnWords), "{offers:?}");
    // The mole, neutral: "Noted." and nothing added; line 2 is the mole, the species word stays.
    let before = v.observations().len();
    v.play(Move::Written("mole".into())).unwrap();
    assert_eq!(v.observations().len(), before);
    assert!(v.description_lines()[0].starts_with("Human. "));
    assert!(v.field(Field::Description).unwrap().contains("mole"));

    // Own lines: his line comes next, and a claim gets its "but".
    let mut v = Visit::open(&b, Lang::En);
    for field in [Field::Species, Field::Trade] {
        fill(&mut v, field);
    }
    v.play(Move::Ask(Field::Description)).unwrap();
    v.describe(["Slight, dry.", "Ink on the fingers."], &carries())
        .unwrap();
    v.play(Move::WriteIt).unwrap();
    v.dictate(["Tall.", "I smell of expensive scent."]).unwrap();
    assert_eq!(v.clerk_moves(), [Move::OwnLine]);
    assert_eq!(v.awaiting_line(), Some(Field::Description));
    let before = v.observations().len();
    v.own_line("\"Just as you say. The cats will find you.\"", Kind::Favour)
        .unwrap();
    assert_eq!(v.observations().len(), before + 1);
}

#[test]
fn own_words_to_his_own_question_wait_for_his_reply() {
    let b = book();
    let mut v = Visit::open(&b, Lang::En);
    v.play(Move::Ask(Field::Trade)).unwrap();
    v.play(Move::Written("wizard".into())).unwrap();
    v.play(Move::SayNothing).unwrap();
    v.play(Move::AskOwn("wizard_words".into())).unwrap();
    v.own_words("They make the room go quiet.").unwrap();
    assert_eq!(v.clerk_moves(), [Move::OwnLine]);
    let before = v.observations().len();
    v.own_line("\"Quiet. Then the barn stays standing.\"", Kind::Neutral)
        .unwrap();
    assert_eq!(
        v.observations().len(),
        before,
        "his questions are not fields"
    );
    assert!(v.clerk_moves().iter().any(|m| matches!(m, Move::Ask(_))));
}

#[test]
fn the_page_shows_own_words_as_said_even_when_they_match_an_id() {
    let b = book();
    let mut v = Visit::open(&b, Lang::En);
    v.play(Move::Ask(Field::OneThing)).unwrap();
    // "plain" is also the id of a written answer: the page must show what was said.
    v.own_words("plain").unwrap();
    v.own_line("\"Just as you say.\"", Kind::Neutral).unwrap();
    let page = v.page();
    let one = page.fields.iter().find(|f| f.field == "one_thing").unwrap();
    assert_eq!(one.written.as_deref(), Some("plain"));
}

#[test]
fn reopening_what_the_hero_is_takes_the_description_out_again() {
    let b = book();
    let mut v = Visit::open(&b, Lang::En);
    for field in [Field::Species, Field::Trade, Field::Description] {
        fill(&mut v, field);
    }
    assert!(v.field(Field::Description).unwrap().starts_with("Human."));
    v.play(Move::Ask(Field::Species)).unwrap();
    v.play(Move::Written("halfling".into())).unwrap();
    v.play(Move::SayNothing).unwrap();
    assert_eq!(v.field(Field::Description), None);
    assert!(v.clerk_moves().contains(&Move::Ask(Field::Description)));
    fill(&mut v, Field::Description);
    assert!(
        v.field(Field::Description)
            .unwrap()
            .starts_with("Halfling.")
    );
}

fn his(id: Option<&str>, text: &str) -> Answered {
    Answered {
        id: id.map(String::from),
        text: text.into(),
    }
}

/// His answers for this hero (decision 0147) stand in place of the written ones; a taken one
/// writes its id where the build reads it and its words where own words go, and his line on it
/// is his to say.
#[test]
fn his_answers_stand_for_the_written_ones_and_a_taken_one_is_kept_whole() {
    let b = book();
    let mut v = Visit::open(&b, Lang::En);
    v.play(Move::Ask(Field::Trade)).unwrap();
    assert!(v.offer(&[
        his(Some("fighter"), "I stand where the trouble is."),
        his(Some("cleric"), "I pray, and it answers."),
        his(Some("wizard"), "I read things I shouldn't."),
        his(Some("barbarian"), "I get angry, usefully."),
    ]));
    let says: Vec<String> = v.offers().iter().map(|o| o.says.clone()).collect();
    assert_eq!(says[2], "I read things I shouldn't.");
    // The other trades stay a tap away; nobody names one of their own.
    let moves: Vec<Move> = v.offers()[4..].iter().map(|o| o.move_.clone()).collect();
    assert_eq!(
        moves,
        [Move::More],
        "the trade takes no own words: {says:?}"
    );
    v.play(Move::Offered(2)).unwrap();
    assert_eq!(v.field(Field::Trade), Some("wizard"));
    assert_eq!(v.awaiting_line(), Some(Field::Trade));
    assert_eq!(v.taken().and_then(|t| t.id.as_deref()), Some("wizard"));
    assert_eq!(
        v.own_account().last().map(String::as_str),
        Some("I read things I shouldn't.")
    );
    let trade = &v.page().fields[3];
    assert_eq!(trade.written.as_deref(), Some("I read things I shouldn't."));
    v.own_line("\"Just as you say. They read back.\"", Kind::Favour)
        .unwrap();
    assert!(v.taken().is_none());
    assert_eq!(v.observations().len(), 1);
    // Asked again with no answers of his, the written pool is back.
    v.play(Move::SayNothing).unwrap();
    v.play(Move::Ask(Field::Trade)).unwrap();
    assert!(matches!(v.offers()[0].move_, Move::Written(_)));
}

/// An answer with an id off the field's list, or one that repeats an id, is dropped; with too
/// few left the written pool answers the question.
#[test]
fn too_few_good_answers_of_his_leave_the_written_pool() {
    let b = book();
    let mut v = Visit::open(&b, Lang::En);
    v.play(Move::Ask(Field::Species)).unwrap();
    assert!(!v.offer(&[
        his(Some("goblin"), "Short, green, and nobody's fool."),
        his(Some("goblin"), "Green, anyway."),
        his(Some("dragon"), "Scales. All of them."),
        his(None, "Does it matter?"),
    ]));
    assert!(matches!(v.offers()[0].move_, Move::Written(_)));
    // Three good ones, and the rest of the species stay a tap away.
    assert!(v.offer(&[
        his(Some("goblin"), "Short, green, and nobody's fool."),
        his(Some("satyr"), "Hooves. I don't apologise."),
        his(Some("human"), "People. The usual sort."),
        his(Some("elf"), "One more than was asked for."),
    ]));
    let offers = v.offers();
    assert_eq!(offers.len(), 4);
    assert_eq!(offers[3].move_, Move::More);
    v.play(Move::More).unwrap();
    assert!(matches!(v.offers()[0].move_, Move::Written(_)));
    assert!(v.play(Move::Offered(0)).is_err());
    // The page keeps the words taken; the book's word for what the hero is opens the description.
    let mut v = Visit::open(&b, Lang::En);
    v.play(Move::Ask(Field::Species)).unwrap();
    v.offer(&[
        his(Some("goblin"), "Short, green, and nobody's fool."),
        his(Some("satyr"), "Hooves. I don't apologise."),
        his(Some("human"), "People. The usual sort."),
    ]);
    v.play(Move::Offered(0)).unwrap();
    assert_eq!(v.field(Field::Species), Some("goblin"));
    assert_eq!(
        v.page().fields[2].written.as_deref(),
        Some("Short, green, and nobody's fool.")
    );
}

/// A Russian run has two pronouns, so two answers; `they` is off its list.
#[test]
fn a_russian_run_takes_two_pronoun_answers() {
    let b = book();
    let mut v = Visit::open(&b, Lang::Ru);
    v.play(Move::Ask(Field::Pronoun)).unwrap();
    assert!(v.offer(&[
        his(Some("they"), "Нас тут много."),
        his(Some("she"), "Она. Спроси на пароме."),
        his(Some("he"), "Он, в хороший день."),
    ]));
    // His two answers, and the player's own words under them.
    let offers = v.offers();
    assert_eq!(offers.len(), 3);
    assert_eq!(offers[2].move_, Move::OwnWords);
    v.play(Move::Offered(0)).unwrap();
    assert_eq!(v.pronoun(), Some(Pronoun::She));
    // The page keeps the book's short word, written beside the name; the words taken are the
    // hero's own account.
    assert_eq!(v.page().fields[1].written.as_deref(), Some("Она."));
    assert!(v.look().contains("Она. Спроси на пароме."), "{}", v.look());
    assert!(v.awaiting_line().is_none(), "the pronoun gets his pen word");
    let mut v = Visit::open(&b, Lang::En);
    v.play(Move::Ask(Field::Pronoun)).unwrap();
    assert!(!v.offer(&[
        his(Some("she"), "She. Ask the ferry."),
        his(Some("he"), "He, on a good day."),
    ]));
}

/// The one thing: the id is the kind he wrote it with, one at least is against the hero, and
/// the kind he wrote is the one the book keeps, whatever his line says later.
#[test]
fn the_one_thing_keeps_the_kind_he_wrote_it_with() {
    let b = book();
    let mut v = Visit::open(&b, Lang::En);
    v.play(Move::Ask(Field::OneThing)).unwrap();
    assert!(!v.offer(&[
        his(Some("favour"), "I never forget a face."),
        his(Some("neutral"), "I hum when I walk."),
        his(Some("favour"), "Dogs like me."),
    ]));
    assert!(v.offer(&[
        his(Some("favour"), "I never forget a face."),
        his(Some("neutral"), "I hum when I walk."),
        his(Some("favour"), "Dogs like me."),
        his(Some("against"), "I owe a man in Saltmouth."),
    ]));
    let says: Vec<String> = v.offers().iter().map(|o| o.says.clone()).collect();
    assert_eq!(
        says[..3],
        [
            "I never forget a face.",
            "I hum when I walk.",
            "I owe a man in Saltmouth."
        ]
    );
    v.play(Move::Offered(1)).unwrap();
    assert_eq!(
        v.page().fields[5].written.as_deref(),
        Some("I hum when I walk.")
    );
    v.own_line("\"Noted.\"", Kind::Against).unwrap();
    assert!(v.observations().is_empty(), "he wrote it neutral");
}

/// A name of his is written as the name, with its namesake line and no turn to take it out.
#[test]
fn a_name_of_his_is_written_as_the_name() {
    let b = book();
    let mut v = Visit::open(&b, Lang::En);
    v.play(Move::Ask(Field::Name)).unwrap();
    assert!(!v.offer(&[his(None, "Corwin Ash"), his(None, "A name\nin two lines")]));
    assert!(v.offer(&[
        his(None, "Corwin Ash"),
        his(None, "Old Peg"),
        his(None, "Tam of the Ferry"),
    ]));
    v.play(Move::Offered(1)).unwrap();
    assert!(v.naming().is_none());
    assert_eq!(v.field(Field::Name), Some("Old Peg"));
    assert_eq!(v.observations().len(), 1, "the namesake line");
}

/// The hero's doodle (CON-110, design §4.6, decision 0150) is named once what the hero is, the
/// trade and how the hero is spoken of are written, by the book's ids.
#[test]
fn the_doodle_is_named_once_species_trade_and_pronoun_are_written() {
    let b = book();
    let mut v = Visit::open(&b, Lang::En);
    fill(&mut v, Field::Species);
    assert_eq!(v.page().doodle, None);
    fill(&mut v, Field::Trade);
    assert_eq!(v.page().doodle, None, "nobody said he or she yet");
    v.play(Move::Ask(Field::Pronoun)).unwrap();
    v.own_words("She.").unwrap();
    v.write_pronoun(Some(Pronoun::She)).unwrap();
    let species = v.field(Field::Species).unwrap().to_owned();
    let trade = v.field(Field::Trade).unwrap().to_owned();
    let doodle = v.page().doodle.expect("a doodle");
    assert_eq!(
        doodle.light,
        format!("heroes/light/{species}-she-{trade}.webp")
    );
    assert_eq!(
        doodle.dark,
        format!("heroes/dark/{species}-she-{trade}.webp")
    );
}

/// Only he and she were drawn: "they" takes one of the two by the hero's name, the same one
/// every time, and none before the name is written.
#[test]
fn a_hero_spoken_of_as_they_takes_one_of_the_two_figures_by_the_name() {
    let b = book();
    let figure = |name: &str| {
        let mut v = Visit::open(&b, Lang::En);
        fill(&mut v, Field::Species);
        fill(&mut v, Field::Trade);
        v.play(Move::Ask(Field::Pronoun)).unwrap();
        v.own_words("They.").unwrap();
        v.write_pronoun(Some(Pronoun::They)).unwrap();
        assert_eq!(v.page().doodle, None, "no name yet");
        v.play(Move::Ask(Field::Name)).unwrap();
        v.own_words(name).unwrap();
        v.write_name(name).unwrap();
        v.page().doodle.expect("a doodle").light
    };
    let ann = figure("Ann");
    assert_eq!(ann, figure("Ann"));
    assert!(ann.contains("-he-") || ann.contains("-she-"), "{ann}");
    assert_ne!(ann, figure("Anm"), "the next name over takes the other");
}

/// Every figure the book can name is in the writers' content `content.lock` pins (nat20-studio's
/// `portraits/heroes/`): each people and trade of the book, he and she, light and dark. A people or
/// a trade added to the book without its figures fails here, not as a 404 on the phone.
#[test]
fn every_doodle_the_book_can_name_is_in_the_studio() {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let raw = std::fs::read_to_string(repo.join("arrivals/lines.json")).expect("the book's lines");
    let lines: serde_json::Value = serde_json::from_str(&raw).expect("json");
    let ids = |list: &str| -> Vec<String> {
        let written = lines[list].as_array().expect("a list");
        written
            .iter()
            .filter_map(|w| w["id"].as_str().map(str::to_owned))
            .collect()
    };
    // The book offers a trade once its template is there; its figure is its look's.
    let present = nat20_api_server::template::present();
    let mut trades = ids("trades");
    trades.retain(|t| present.contains(&t.as_str()));
    let species = ids("species");
    // An empty list would pass the loop below without looking at one file.
    assert!(!species.is_empty() && !trades.is_empty());
    let heroes = nat20_table::pack::studio().join("portraits/heroes");
    let mut missing = Vec::new();
    for people in &species {
        for trade in &trades {
            for who in ["he", "she"] {
                for theme in ["light", "dark"] {
                    let look = nat20_table::arrivals::look_of(trade);
                    let file = heroes
                        .join(theme)
                        .join(format!("{people}-{who}-{look}.webp"));
                    if !file.is_file() {
                        missing.push(file.display().to_string());
                    }
                }
            }
        }
    }
    assert!(missing.is_empty(), "no figure for: {missing:#?}");
}
