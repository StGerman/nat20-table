//! The visit's form check (CON-90, own-hero design §4.1 to §4.6, exit row 4's table half): "Sign."
//! is never offered while one of the seven fields is empty, whatever the order; a struck
//! observation is absent from the entry; the species word and the carried line cannot be changed
//! by own words. No model: his own lines are fixed strings here.

use std::path::Path;

use nat20_table::arrivals::{Book, Field, Kind, Lang, Move, Pronoun, Visit};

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
    v.play(Move::MoreSpecies).unwrap();
    assert_eq!(v.offers().len(), 13);
    v.play(Move::Written("goblin".into())).unwrap();
    assert_eq!(v.field(Field::Species), Some("goblin"));
}

#[test]
fn the_pronoun_and_the_trade_take_no_own_words() {
    let b = book();
    let mut v = Visit::open(&b, Lang::En);
    for field in [Field::Pronoun, Field::Trade] {
        v.play(Move::Ask(field)).unwrap();
        assert!(!v.offers().iter().any(|o| o.move_ == Move::OwnWords));
        assert!(v.own_words("She.").is_err());
        assert_eq!(v.field(field), None);
        let first = v.offers()[0].move_.clone();
        v.play(first).unwrap();
        if v.offers().iter().any(|o| o.move_ == Move::SayNothing) {
            v.play(Move::SayNothing).unwrap();
        }
    }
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
