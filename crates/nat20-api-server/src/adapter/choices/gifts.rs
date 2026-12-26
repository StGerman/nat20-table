//! What a Sorcerer's Metamagic, a Warlock's Eldritch Invocations, a Hunter's prey and a Druid's
//! land and beast forms are called and read as in a list of level-up options: core has their SRD
//! rules, which run long and speak of rolls, or no line at all.

/// The invocations taken for one cantrip, a feat of core's for each cantrip.
const FOR_A_CANTRIP: [&str; 3] = ["agonizing_blast", "eldritch_spear", "repelling_blast"];

/// The option id and name of an invocation taken for one cantrip, from the feat's id: its last
/// part alone is the cantrip, the same for all three.
pub(super) fn for_a_cantrip(feat: &str) -> Option<(String, String)> {
    let (rest, cantrip) = feat.rsplit_once('.')?;
    let invocation = rest.rsplit('.').next()?;
    let title = |id: &str| crate::adapter::names::title(&id.replace('_', " "));
    FOR_A_CANTRIP.contains(&invocation).then(|| {
        (
            format!("{invocation}_{cantrip}"),
            format!("{} ({})", title(invocation), title(cantrip)),
        )
    })
}

/// The line of a Metamagic option, by its option id: what it does, then its price.
pub(super) fn metamagic_line(id: &str) -> Option<&'static str> {
    Some(match id {
        "careful_spell" => "Your spell spares friends caught in it. Costs 1 Sorcery Point.",
        "distant_spell" => {
            "Your spell flies twice as far, and one that needs your touch works at 30 feet. Costs 1 \
             Sorcery Point."
        }
        "empowered_spell" => {
            "When your spell's damage comes out low, its lowest dice are rolled again. Costs 1 \
             Sorcery Point."
        }
        "extended_spell" => {
            "A spell that lasts a minute or more lasts twice as long, and it is harder to knock you \
             out of it. Costs 1 Sorcery Point."
        }
        "heightened_spell" => {
            "One enemy finds it harder to resist your spell. Costs 2 Sorcery Points."
        }
        "quickened_spell" => {
            "You cast in a blink and can still act this turn: strike, run or throw a cantrip. Costs \
             2 Sorcery Points."
        }
        "seeking_spell" => "When your spell misses, you aim it again. Costs 1 Sorcery Point.",
        "subtle_spell" => "You cast without a word or a gesture. Costs 1 Sorcery Point.",
        "transmuted_spell" => {
            "You change what your spell is made of: acid, cold, fire, lightning, poison or thunder. \
             Costs 1 Sorcery Point."
        }
        "twinned_spell" => {
            "A spell that can take on more creatures, such as Charm Person, takes one more. Costs 1 \
             Sorcery Point."
        }
        _ => return None,
    })
}

/// The line of an Eldritch Invocation, by its option id.
pub(super) fn invocation_line(id: &str) -> Option<&'static str> {
    Some(match id {
        _ if id.starts_with("agonizing_blast_") => {
            "This cantrip hits harder: your Charisma bonus is added to its damage."
        }
        _ if id.starts_with("eldritch_spear_") => {
            "This cantrip reaches 30 feet farther for each of your Warlock levels."
        }
        _ if id.starts_with("repelling_blast_") => {
            "When this cantrip hits, it throws its target up to 10 feet back, unless they are bigger \
             than a horse."
        }
        "armor_of_shadows" => {
            "Magic guards you like armor, at no cost, while you wear no real armor (Mage Armor)."
        }
        "devils_sight" => {
            "You see in the dark as in daylight, out to 120 feet, magical darkness too."
        }
        "eldritch_mind" => "It is harder to knock you out of a spell you are keeping up.",
        "fiendish_vigor" => {
            "At no cost, a little extra health that takes the first wounds (False Life)."
        }
        "lessons_of_the_first_ones" => {
            "You learn one more talent, such as Alert or Skilled. You say which next."
        }
        "mask_of_many_faces" => {
            "At no cost, another face and other clothes for an hour (Disguise Self)."
        }
        "misty_visions" => {
            "At no cost, silent pictures in the air that move as you tell them (Silent Image)."
        }
        "pact_of_the_blade" => {
            "You call a weapon into your hand and strike with it by your Charisma, not your \
             strength."
        }
        "pact_of_the_tome" => {
            "You carry a book of shadows: three more cantrips and two rituals, from any kind of \
             magic."
        }
        _ => return None,
    })
}

/// The line of an Eldritch Invocation the hero may give up, when more goes with it than its own
/// line says.
pub(super) fn held_invocation_line(id: &str) -> Option<&'static str> {
    Some(match id {
        "lessons_of_the_first_ones" => {
            "It taught you one more talent. Give it up, and that talent goes too."
        }
        "pact_of_the_tome" => {
            "It gave you your book of shadows. Give it up, and the book's cantrips and rituals go \
             too."
        }
        _ => return None,
    })
}

/// The line of a Hunter's Prey option, by its option id.
pub(super) fn prey_line(id: &str) -> Option<&'static str> {
    Some(match id {
        "colossus_slayer" => {
            "Once a turn, your weapon wounds deeper when the enemy is already hurt."
        }
        "horde_breaker" => {
            "Once a turn, when you strike at an enemy, you strike at another beside them too."
        }
        _ => return None,
    })
}

/// The line of a land of the Circle of the Land, by its option id: the spells it keeps prepared.
pub(super) fn land_line(id: &str) -> Option<&'static str> {
    Some(match id {
        "arid" => {
            "Dry country lends you fire and heat haze: Blur, Burning Hands and Fire Bolt are always ready."
        }
        "polar" => {
            "Frozen country lends you its cold: Hold Person and Ray of Frost are always ready."
        }
        "temperate" => {
            "Woods and fields lend you mist, storm and slumber: Misty Step, Shocking Grasp and Sleep are always ready."
        }
        "tropical" => {
            "Hot wet country lends you its poisons: Acid Splash and Ray of Sickness are always ready."
        }
        _ => return None,
    })
}
