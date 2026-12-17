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

fn templates() -> Vec<HeroTemplate> {
    TRADES
        .iter()
        .map(|t| template::read(t).unwrap_or_else(|e| panic!("{e}")))
        .collect()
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

/// Every one of the 720 orders, for every trade: the fitted hero always keeps both limits, and
/// an order is taken exactly when it keeps them.
#[test]
fn every_order_of_the_scores_keeps_the_two_limits() {
    let species = human();
    for t in &templates() {
        for order in permutations(&ABILITIES) {
            let picks = Picks {
                order: Some(order.clone()),
                ..Picks::default()
            };
            let fitted = template::fit(t, &species, &picks, "hero", "Hero").unwrap();
            let h = &fitted.hero;
            let mut scores: Vec<u8> = ABILITIES.iter().map(|a| score(h, *a)).collect();
            scores.sort_unstable_by(|a, b| b.cmp(a));
            assert_eq!(scores, STANDARD_ARRAY, "{} {order:?}", t.trade);
            let main = score(h, t.open.ability);
            assert!(
                main >= scores[1],
                "{} {order:?}: the trade's ability is low",
                t.trade
            );
            assert!(
                score(h, Ability::Constitution) > scores[5],
                "{} {order:?}: Constitution is the lowest",
                t.trade
            );
            let keeps = order.iter().position(|a| *a == t.open.ability) <= Some(1)
                && order[5] != Ability::Constitution;
            assert_eq!(fitted.refused.is_empty(), keeps, "{} {order:?}", t.trade);
            if keeps {
                assert_eq!(score(h, order[0]), 15);
            }
        }
    }
}

/// Every legal pick of every list is taken; each kind of illegal pick is refused and the
/// template's stays.
#[test]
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
