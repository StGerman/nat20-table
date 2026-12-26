//! What each beast a Druid can become is good for, as a line in a list of level-up options: core's
//! line for a form says only that the Druid knows it.

/// Every form of Wild Shape up to level 4, by its option id: what the beast does that a person
/// can't, by its SRD 5.2.1 stat block, and no number.
const FORMS: [(&str, &str); 41] = [
    (
        "ape",
        "A gorilla's build: climbs, strikes with its fists and can throw a rock.",
    ),
    (
        "baboon",
        "A small climber. Its bite is weak, but misses less when one of your party stands beside the enemy.",
    ),
    (
        "badger",
        "Small and slow. It digs through soft earth and sees a little way in the dark.",
    ),
    (
        "black_bear",
        "Claws hard, climbs and swims, sees in the dark and misses little around it.",
    ),
    (
        "boar",
        "From a run its tusks throw an enemy down. The worse it is hurt, the surer it strikes.",
    ),
    (
        "camel",
        "Big, and faster than it looks, sees in the dark, bites if it must.",
    ),
    (
        "cat",
        "Small and quick. It climbs, sees in the dark, and nobody looks at it twice.",
    ),
    (
        "constrictor_snake",
        "Swims, bites, and winds around an enemy so that they cannot walk away.",
    ),
    (
        "crab",
        "Tiny. It walks the bottom, and feels what is near it without seeing.",
    ),
    (
        "crocodile",
        "Swims well. Its jaws close on an enemy and hold them fast.",
    ),
    (
        "deer",
        "Runs fast and slips away from an enemy before they can strike.",
    ),
    (
        "draft_horse",
        "Big and strong: kicks hard and carries a rider or a load.",
    ),
    (
        "elk",
        "Runs fast. From a run its antlers throw an enemy down, even a big one.",
    ),
    ("frog", "Tiny. It swims and leaps far for its size."),
    (
        "giant_badger",
        "Digs through earth and bites hard, sees in the dark.",
    ),
    (
        "giant_centipede",
        "Climbs walls, and its bite poisons: until your next turn a bitten enemy misses more often.",
    ),
    (
        "giant_crab",
        "Swims, and is hard to hurt through its shell. Its claws seize an enemy and hold.",
    ),
    (
        "giant_fire_beetle",
        "Shines like a torch and climbs. Hardly a fighter.",
    ),
    (
        "giant_frog",
        "Leaps far and swims. It seizes an enemy with its mouth and can swallow a small one.",
    ),
    (
        "giant_goat",
        "Climbs cliffs, and butts from a run so hard that an enemy goes down.",
    ),
    (
        "giant_lizard",
        "Big and quick, walks up walls and along ceilings, bites hard.",
    ),
    (
        "giant_rat",
        "Climbs, and bites better when one of your party stands beside its prey.",
    ),
    (
        "giant_venomous_snake",
        "Quick, swims, and lunges to bite from ten feet away. Its venom hurts on top of the bite.",
    ),
    (
        "giant_weasel",
        "Quick and hard to hit. It climbs, bites and sees in the dark.",
    ),
    (
        "giant_wolf_spider",
        "Walks up walls and along ceilings, and its bite carries venom.",
    ),
    (
        "goat",
        "Climbs where people cannot. It butts, but not hard.",
    ),
    (
        "hyena",
        "Runs fast, and hunts best with others: it bites better when one of your party is beside the enemy.",
    ),
    (
        "jackal",
        "Keen ears and nose, and sees far in the dark. A scout, no fighter.",
    ),
    ("lizard", "Tiny. It walks up walls and along ceilings."),
    (
        "mastiff",
        "A big dog with a keen nose. Its bite can bring an enemy down.",
    ),
    ("mule", "Carries what a horse would, and kicks."),
    (
        "panther",
        "Runs and climbs fast, claws hard, and can leave a fight without being struck.",
    ),
    ("pony", "Carries a small rider or a load, and kicks."),
    (
        "rat",
        "Tiny. It climbs, sees a little in the dark and slips past an enemy's feet.",
    ),
    (
        "riding_horse",
        "Nobody runs faster. It carries a rider and kicks hard.",
    ),
    ("scorpion", "Tiny and slow, with venom in its sting."),
    (
        "spider",
        "Tiny. It walks up walls and along ceilings, and its bite carries a drop of venom.",
    ),
    (
        "venomous_snake",
        "Small, swims, and its venom hurts more than its teeth.",
    ),
    (
        "warhorse",
        "As fast as a riding horse, and made for battle: from a run it throws an enemy down.",
    ),
    ("weasel", "Tiny and quick. It climbs and sees in the dark."),
    (
        "wolf",
        "Runs fast, sees in the dark, and its bite brings an enemy down. In a pack, with one of your party beside the enemy, it seldom misses.",
    ),
];

/// The line of a form, by the last part of its feat's id.
pub(super) fn line(form: &str) -> Option<&'static str> {
    FORMS
        .iter()
        .find(|(id, _)| *id == form)
        .map(|(_, line)| *line)
}

#[cfg(test)]
mod tests {
    use nat20_core::registry::registry::FeatsRegistry;

    use super::{FORMS, line};

    /// A core pin that adds a form brings its line.
    #[test]
    fn every_form_core_has_reads_as_a_line() {
        let ids: Vec<String> = FeatsRegistry::keys()
            .map(ToString::to_string)
            .filter(|id| id.contains(".wild_shape."))
            .collect();
        for id in &ids {
            let form = id.rsplit('.').next().unwrap_or(id);
            assert!(line(form).is_some(), "{form} has no line");
        }
        assert_eq!(ids.len(), FORMS.len());
    }
}
