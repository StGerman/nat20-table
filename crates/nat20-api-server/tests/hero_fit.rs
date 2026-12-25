//! AGT-183, own-hero exit row 10 (design §4.9, §7 E18) at a test with no model: the clerk's
//! picks are checked by code, over generated picks. Every order of the six abilities is taken
//! only when the two limits hold (the trade's ability never below the second-best score,
//! Constitution never the lowest); an illegal pick of any kind takes the template's and says
//! why; no pick takes a skill or spell another part of the hero already gives.

use nat20_api_contract::{Ability, Skill};
use nat20_api_server::template::{self, HeroTemplate, Picks, STANDARD_ARRAY, TRADES};

const ABILITIES: [Ability; 6] = [
    Ability::Strength,
    Ability::Dexterity,
    Ability::Constitution,
    Ability::Intelligence,
    Ability::Wisdom,
    Ability::Charisma,
];

/// Every trade on every background a written origin can carry (design §4.8).
fn templates() -> Vec<HeroTemplate> {
    let backgrounds = template::read_backgrounds().unwrap();
    let mut all = Vec::new();
    for t in TRADES {
        let t = template::read(t).unwrap_or_else(|e| panic!("{e}"));
        for b in &backgrounds.backgrounds {
            all.push(
                template::with_background(&t, &backgrounds, &b.id)
                    .unwrap_or_else(|e| panic!("{e}")),
            );
        }
    }
    all
}

fn human() -> template::SpeciesDefaults {
    template::read_species()
        .unwrap()
        .species
        .into_iter()
        .find(|s| s.species == "nat20_core::species.human")
        .unwrap()
}

fn permutations(items: &[Ability]) -> Vec<Vec<Ability>> {
    if items.len() <= 1 {
        return vec![items.to_vec()];
    }
    let mut all = Vec::new();
    for (i, first) in items.iter().enumerate() {
        let mut rest = items.to_vec();
        rest.remove(i);
        for mut tail in permutations(&rest) {
            tail.insert(0, *first);
            all.push(tail);
        }
    }
    all
}

fn score(h: &nat20_api_contract::PregenFile, a: Ability) -> u8 {
    let s = &h.ability_scores;
    match a {
        Ability::Strength => s.strength,
        Ability::Dexterity => s.dexterity,
        Ability::Constitution => s.constitution,
        Ability::Intelligence => s.intelligence,
        Ability::Wisdom => s.wisdom,
        Ability::Charisma => s.charisma,
    }
}

/// Every one of the 720 orders with every bonus of the background's three, for every trade: the
/// fitted hero always keeps both limits on the scores it ends with (bonus included), and the
/// clerk's order and bonus are both taken exactly when together they keep them.
#[test]
fn every_order_and_bonus_keeps_the_two_limits() {
    let species = human();
    for t in &templates() {
        let bg = &t.open.background_abilities;
        let mut bonuses = Vec::new();
        for p2 in bg {
            for p1 in bg {
                if p2 != p1 {
                    bonuses.push((*p2, *p1));
                }
            }
        }
        for order in permutations(&ABILITIES) {
            for (p2, p1) in &bonuses {
                let picks = Picks {
                    order: Some(order.clone()),
                    plus_2: Some(*p2),
                    plus_1: Some(*p1),
                    ..Picks::default()
                };
                let fitted = template::fit(t, &species, &picks, "hero", "Hero").unwrap();
                let h = &fitted.hero;
                let mut scores: Vec<u8> = ABILITIES.iter().map(|a| score(h, *a)).collect();
                scores.sort_unstable_by(|a, b| b.cmp(a));
                assert_eq!(scores, STANDARD_ARRAY, "{} {order:?}", t.trade);
                assert_eq!(
                    template::limits(&h.ability_scores, t.open.ability),
                    None,
                    "{} {order:?} +2 {p2:?} +1 {p1:?}",
                    t.trade
                );
                let mut wanted = h.ability_scores.clone();
                for (a, v) in order.iter().zip(STANDARD_ARRAY) {
                    match a {
                        Ability::Strength => wanted.strength = v,
                        Ability::Dexterity => wanted.dexterity = v,
                        Ability::Constitution => wanted.constitution = v,
                        Ability::Intelligence => wanted.intelligence = v,
                        Ability::Wisdom => wanted.wisdom = v,
                        Ability::Charisma => wanted.charisma = v,
                    }
                }
                wanted.plus_2 = *p2;
                wanted.plus_1 = *p1;
                let keeps = template::limits(&wanted, t.open.ability).is_none();
                assert_eq!(
                    fitted.refused.is_empty(),
                    keeps,
                    "{} {order:?} +2 {p2:?} +1 {p1:?}: {:?}",
                    t.trade,
                    fitted.refused
                );
                if keeps {
                    assert_eq!(h.ability_scores, wanted);
                }
            }
        }
    }
}

/// The case Copilot found: a Fighter's Dexterity first and +2 Constitution +1 Dexterity would
/// end Strength third, so it is not taken as asked.
#[test]
fn a_bonus_that_drops_the_trades_ability_to_third_is_refused() {
    let species = human();
    let fighter = templates()
        .into_iter()
        .find(|t| t.trade == "fighter")
        .unwrap();
    let picks = Picks {
        order: Some(vec![
            Ability::Dexterity,
            Ability::Strength,
            Ability::Constitution,
            Ability::Intelligence,
            Ability::Wisdom,
            Ability::Charisma,
        ]),
        plus_2: Some(Ability::Constitution),
        plus_1: Some(Ability::Dexterity),
        ..Picks::default()
    };
    let fitted = template::fit(&fighter, &species, &picks, "hero", "Hero").unwrap();
    assert!(!fitted.refused.is_empty());
    assert_eq!(
        template::limits(&fitted.hero.ability_scores, Ability::Strength),
        None
    );
}

/// Every legal pick of every list is taken; each kind of illegal pick is refused and the
/// template's stays.
#[test]
#[expect(clippy::too_many_lines, reason = "older than the limit, decision 0160")]
fn an_illegal_pick_takes_the_templates_and_says_why() {
    let species = human();
    for t in &templates() {
        let default = template::fit(t, &species, &Picks::default(), "hero", "Hero").unwrap();
        assert!(default.refused.is_empty());
        let bad: Vec<Picks> = vec![
            Picks {
                arms: Some("a_ballista".into()),
                ..Picks::default()
            },
            Picks {
                order: Some(vec![Ability::Strength; 6]),
                ..Picks::default()
            },
            Picks {
                plus_2: Some(t.open.background_abilities[0]),
                plus_1: Some(t.open.background_abilities[0]),
                ..Picks::default()
            },
            Picks {
                plus_2: ABILITIES
                    .into_iter()
                    .find(|a| !t.open.background_abilities.contains(a)),
                ..Picks::default()
            },
            Picks {
                // Human's Skillful gives Survival; Stealth is on no trade's list.
                skills: Some(vec![Skill::Survival, Skill::Stealth]),
                ..Picks::default()
            },
            Picks {
                skills: Some(vec![t.open.skills.from[0]]),
                ..Picks::default()
            },
            Picks {
                choices: [(
                    "choice.cantrips".to_string(),
                    vec!["nat20_core::spell.fireball".to_string()],
                )]
                .into_iter()
                .collect(),
                ..Picks::default()
            },
        ];
        for p in bad {
            let fitted = template::fit(t, &species, &p, "hero", "Hero").unwrap();
            assert_eq!(
                fitted.refused.len(),
                1,
                "{} {p:?}: {:?}",
                t.trade,
                fitted.refused
            );
            assert_eq!(fitted.hero, default.hero, "{} {p:?}", t.trade);
        }
        // Every option of every list, in turn.
        for (prompt, list) in &t.open.choices {
            for start in 0..list.from.len() {
                let chosen: Vec<String> = (0..list.count)
                    .map(|i| list.from[(start + i) % list.from.len()].clone())
                    .collect();
                let p = Picks {
                    choices: [(prompt.clone(), chosen.clone())].into_iter().collect(),
                    ..Picks::default()
                };
                let fitted = template::fit(t, &species, &p, "hero", "Hero").unwrap();
                assert!(
                    fitted.refused.is_empty(),
                    "{} {prompt} {chosen:?}: {:?}",
                    t.trade,
                    fitted.refused
                );
                let got = fitted
                    .hero
                    .choices
                    .iter()
                    .find(|c| &c.prompt_id == prompt)
                    .unwrap();
                assert_eq!(got.picks, chosen);
            }
        }
        for a in &t.arms {
            let p = Picks {
                arms: Some(a.id.clone()),
                ..Picks::default()
            };
            assert!(
                template::fit(t, &species, &p, "hero", "Hero")
                    .unwrap()
                    .refused
                    .is_empty()
            );
        }
        let p2 = t.open.background_abilities[2];
        let p1 = t.open.background_abilities[1];
        let p = Picks {
            plus_2: Some(p2),
            plus_1: Some(p1),
            ..Picks::default()
        };
        let fitted = template::fit(t, &species, &p, "hero", "Hero").unwrap();
        assert!(fitted.refused.is_empty());
        assert_eq!(
            (
                fitted.hero.ability_scores.plus_2,
                fitted.hero.ability_scores.plus_1
            ),
            (p2, p1)
        );
    }
}
