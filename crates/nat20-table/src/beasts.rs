//! A creature in a Beast's shape (Wild Shape, CON-114), as the seat, the Narrator and the AI
//! players read it: the line when the shape is taken or gone, its name, and what a beast strikes
//! with. The shape comes from the engine's `form` and `form_changed`; nobody remembers it.

use std::collections::HashMap;
use std::sync::OnceLock;

use nat20_api_contract::{Form, FormReason};
use nat20_seat_contract::Language;
use serde::Deserialize;

use crate::seat_lines::ru_dictionary;

/// Every beast a Druid can become up to level 4, with its name as in «облик волка» and as in
/// «обернуться волком».
fn cases() -> &'static HashMap<String, (String, String)> {
    #[derive(Deserialize)]
    struct File {
        cases: HashMap<String, (String, String)>,
    }
    static CASES: OnceLock<HashMap<String, (String, String)>> = OnceLock::new();
    CASES.get_or_init(|| {
        serde_json::from_str::<File>(include_str!("ru/beasts.json"))
            .expect("ru/beasts.json maps a beast to two cases")
            .cases
    })
}

/// The beast inside a sentence: `giant rat`, «огромная крыса».
pub fn name(form: &Form, language: Language) -> String {
    let own = match language {
        Language::En => None,
        Language::Ru => ru_dictionary().things.get(&form.id),
    };
    own.unwrap_or(&form.name).to_lowercase()
}

/// `a wolf`, `an elk`.
fn with_article(beast: &str) -> String {
    let article = if beast.starts_with(['a', 'e', 'i', 'o', 'u']) {
        "an"
    } else {
        "a"
    };
    format!("{article} {beast}")
}

/// What stands after a creature's conditions in a state the agents read: `, in the shape of a wolf`.
pub fn tail(form: Option<&Form>) -> String {
    form.map_or_else(String::new, |f| {
        let beast = with_article(&name(f, Language::En));
        format!(", in the shape of {beast}")
    })
}

/// The sheet's line while its owner is a beast.
pub fn sheet_line(form: &Form, language: Language) -> String {
    let beast = name(form, language);
    match language {
        Language::En => format!(
            "You are {} now. Your things have become part of the beast, and come back when you are yourself again.",
            with_article(&beast)
        ),
        Language::Ru => format!(
            "Сейчас ты {beast}. Твои вещи слились со зверем и вернутся, когда снова станешь собой."
        ),
    }
}

/// The story's line when `who` takes a shape or is out of one. `form` is the shape now, `was` the
/// one before.
pub fn line(
    who: &str,
    form: Option<&Form>,
    was: Option<&Form>,
    reason: FormReason,
    language: Language,
) -> Option<String> {
    let shape = form.or(was)?;
    let beast = name(shape, language);
    Some(match language {
        Language::En => match reason {
            FormReason::Taken => format!("{who} takes the shape of {}.", with_article(&beast)),
            FormReason::Left => format!("{who} is back on two legs."),
            FormReason::Expired => {
                format!("The {beast}'s time is up. {who} is back on two legs.")
            }
            FormReason::Dropped => format!("Where the {beast} was, there is only {who}."),
        },
        Language::Ru => {
            let (of, into) = cases()
                .get(&shape.id)
                .map_or((beast.as_str(), beast.as_str()), |(of, into)| (of, into));
            match reason {
                FormReason::Taken => format!("{who} оборачивается {into}."),
                FormReason::Left => format!("{who} снова на двух ногах."),
                FormReason::Expired => {
                    format!("Время {of} вышло. {who} снова на двух ногах.")
                }
                FormReason::Dropped => {
                    format!("На месте {of} теперь только {who}.")
                }
            }
        }
    })
}

/// What a beast strikes with, in Russian, by the engine's id of it (`wolf_bite`): the blow, and
/// the bare word for a line that names the blow otherwise. None for anything else's weapon.
pub fn blow_ru(weapon: &str) -> Option<(String, &'static str)> {
    let (beast, part) = weapon.rsplit_once('_')?;
    let of = &cases().get(beast)?.0;
    Some(match part {
        "bite" => (format!("Укус {of}"), "укус"),
        "hooves" => ("Удар копытами".into(), "копыта"),
        "ram" => ("Удар рогами".into(), "рога"),
        "gore" => ("Удар клыками".into(), "клыки"),
        "claw" => ("Удар клешнёй".into(), "клешня"),
        "rend" | "scratch" => ("Удар когтями".into(), "когти"),
        "sting" => ("Удар жалом".into(), "жало"),
        "fist" => ("Удар кулаком".into(), "кулак"),
        "rock" => ("Бросок камня".into(), "камень"),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use nat20_api_contract::{CommandResult, EventKind, Response, State};

    use super::*;
    use crate::seat_data::{sheet_data, unavailable_of};
    use crate::seat_lines::{PeopleBook, SeatContext, SeatNames, SeatSite, seat_line};

    const FIXTURE: &str = include_str!("../../../contract/fixtures/beast_shape.jsonl");

    /// What the engine answered, step by step.
    fn answers() -> Vec<Response> {
        FIXTURE
            .lines()
            .map(|step| {
                let step: serde_json::Value = serde_json::from_str(step).unwrap();
                serde_json::from_value(step["response"].clone()).unwrap()
            })
            .collect()
    }

    /// The seat's lines of the turn that ends in `reason`, from the first event of its command.
    fn told(reason: FormReason, language: Language) -> Vec<String> {
        let names = SeatNames::new(language, Vec::new(), PeopleBook::default());
        let ctx = SeatContext {
            names: &names,
            human: Some("teasel"),
            site: SeatSite::Seat,
            party: None,
            card: None,
        };
        let with = answers()
            .into_iter()
            .find(|a| {
                a.events.iter().any(
                    |e| matches!(&e.kind, EventKind::FormChanged { reason: r, .. } if *r == reason),
                )
            })
            .expect("the fixture has the change");
        with.events
            .iter()
            .filter_map(|e| seat_line(e, &ctx))
            .collect()
    }

    fn form(id: &str, name: &str) -> Form {
        Form {
            id: id.into(),
            name: name.into(),
        }
    }

    #[test]
    fn every_beast_has_its_russian_name() {
        assert_eq!(cases().len(), 41);
        for beast in cases().keys() {
            assert!(
                ru_dictionary().things.contains_key(beast),
                "{beast} has no Russian name"
            );
        }
    }

    #[test]
    fn a_shape_is_told_as_it_comes_and_goes() {
        let wolf = form("wolf", "Wolf");
        let elk = form("elk", "Elk");
        let en = |f, w, r| line("Teasel", f, w, r, Language::En).unwrap();
        let ru = |f, w, r| line("Тизель", f, w, r, Language::Ru).unwrap();
        assert_eq!(
            en(Some(&wolf), None, FormReason::Taken),
            "Teasel takes the shape of a wolf."
        );
        assert_eq!(
            en(Some(&elk), Some(&wolf), FormReason::Taken),
            "Teasel takes the shape of an elk."
        );
        assert_eq!(
            en(None, Some(&elk), FormReason::Dropped),
            "Where the elk was, there is only Teasel."
        );
        assert_eq!(
            ru(Some(&wolf), None, FormReason::Taken),
            "Тизель оборачивается волком."
        );
        assert_eq!(
            ru(None, Some(&wolf), FormReason::Dropped),
            "На месте волка теперь только Тизель."
        );
    }

    #[test]
    fn a_beast_strikes_with_its_own_body() {
        let blow = |id| blow_ru(id).map(|(blow, _)| blow);
        assert_eq!(blow("black_bear_rend").as_deref(), Some("Удар когтями"));
        assert_eq!(
            blow("giant_wolf_spider_bite").as_deref(),
            Some("Укус огромного паука-волка")
        );
        assert_eq!(blow("dire_wolf_bite"), None);
        assert_eq!(blow("longsword"), None);
    }

    /// The fall is told before the shape goes (Vera, on the design's §10), and taking a shape is
    /// told once.
    #[test]
    fn the_seat_tells_the_fall_and_then_the_shape() {
        let taken = told(FormReason::Taken, Language::En);
        assert_eq!(
            taken,
            [
                "Teasel takes the shape of a wolf.",
                "Teasel has 11/19 Hit Points and 2 temporary."
            ]
        );
        let fell = told(FormReason::Dropped, Language::Ru);
        let at = |words: &str| fell.iter().position(|l| l.contains(words)).unwrap();
        assert!(at("падает без сознания") < at("На месте волка"), "{fell:?}");
    }

    /// The agents' states and the hero's own sheet say what shape a creature is in, and the seat
    /// lists none of the spells a beast can't cast.
    #[test]
    fn a_wolf_is_a_wolf_to_everyone() {
        let names = SeatNames::new(Language::Ru, Vec::new(), PeopleBook::default());
        let (mut players, mut sheets, mut lists) = (0, 0, 0);
        for answer in answers() {
            match answer.result {
                Some(CommandResult::GetState { state }) => {
                    let is_wolf = match &state {
                        State::Dm { creatures, .. } => creatures.iter().any(|c| c.form.is_some()),
                        State::Player { me, others, .. } => {
                            me.form.is_some() || others.iter().any(|c| c.form.is_some())
                        }
                    };
                    let read = crate::view::format_state(&state);
                    assert_eq!(read.contains("in the shape of a wolf"), is_wolf, "{read}");
                    players += usize::from(is_wolf);
                }
                Some(CommandResult::GetSheet { sheet }) if sheet.form.is_some() => {
                    let read = crate::seat_views::sheet_ru(&sheet, &names);
                    assert!(read.contains("Сейчас ты волк."), "{read}");
                    let shown = sheet_data(&sheet, &names, &Default::default()).shown;
                    assert_eq!(shown["wolf"], "волк");
                    sheets += 1;
                }
                Some(CommandResult::LegalActions {
                    unavailable,
                    budget,
                    ..
                }) if unavailable
                    .iter()
                    .any(|u| u.option_id.0 == "cast/cure_wounds/1") =>
                {
                    let seat = unavailable_of(&unavailable, budget.as_ref(), &names, None);
                    assert!(seat.iter().all(|u| !u.option.starts_with("cast/")));
                    lists += 1;
                }
                _ => {}
            }
        }
        assert!(players > 0 && sheets > 0 && lists > 0);
    }
}
