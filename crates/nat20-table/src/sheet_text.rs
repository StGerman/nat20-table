//! A character's sheet as its player and the suggester read it: plain lines (AGT-215, decision
//! 0181). They are about 40% shorter than the same sheet as JSON. TOON and TRON save half of that,
//! and Sol made no mistake in reading any of the four.
//!
//! The save DC keeps its name on the wire, `save_dc`: the leak scan takes "DC 13" in what an agent
//! reads for a hidden number, and this one is the character's own.
//!
//! Whatever is false, empty or absent is left out. A field new on the sheet needs its line here: the
//! test below fails until it has one.

use std::fmt::Display;

use nat20_api_contract::{
    AbilityLine, FeatureLine, ItemLine, ProficiencyLevel, Recharge, ResourcePool, Sheet, SkillLine,
    SpellLine,
};
use serde::Serialize;

/// The sheet, a line for each part.
pub(crate) fn sheet_lines(sheet: &Sheet) -> String {
    let mut lines = Lines::default();
    who(&mut lines, sheet);
    numbers(&mut lines, sheet);
    state(&mut lines, sheet);
    magic(&mut lines, sheet);
    goods(&mut lines, sheet);
    lines.0.join("\n")
}

#[derive(Default)]
struct Lines(Vec<String>);

impl Lines {
    /// One line, `label: rows`, when there are rows.
    fn list(&mut self, label: &str, rows: impl IntoIterator<Item = String>) {
        let rows: Vec<String> = rows.into_iter().collect();
        if !rows.is_empty() {
            self.0.push(format!("{label}: {}", rows.join("; ")));
        }
    }
}

/// A value's own word on the wire, such as `long_rest`, or its JSON.
fn word(value: impl Serialize) -> String {
    match serde_json::to_value(value) {
        Ok(serde_json::Value::String(word)) => word,
        Ok(other) => other.to_string(),
        Err(_) => String::new(),
    }
}

/// `text` when `said`, nothing otherwise.
fn only(said: bool, text: &str) -> &str {
    if said { text } else { "" }
}

/// `before` and the value, when there is one.
fn with(before: &str, value: Option<impl Display>) -> String {
    value.map_or_else(String::new, |value| format!("{before}{value}"))
}

fn who(lines: &mut Lines, sheet: &Sheet) {
    let Sheet {
        handle,
        name,
        side,
        level,
        class,
        subclass,
        species,
        form,
        ..
    } = sheet;
    lines.0.push(format!(
        "{name} (handle {}), {species}{}{}{}, side {}",
        handle.0,
        with(" ", class.as_ref()),
        with(", ", subclass.as_ref()),
        with(", level ", level.as_ref()),
        word(side),
    ));
    lines.list(
        "In the shape of a Beast, whose numbers these are",
        form.iter().map(|form| form.name.clone()),
    );
}

fn numbers(lines: &mut Lines, sheet: &Sheet) {
    let Sheet {
        proficiency_bonus,
        abilities,
        skills,
        ac,
        speed_ft,
        initiative_bonus,
        passive_perception,
        hp,
        hp_max,
        temp_hp,
        hit_dice,
        ..
    } = sheet;
    lines.0.push(format!(
        "Hit Points {hp} of {hp_max}{}, Armor Class {ac}, Speed {speed_ft} ft, Initiative {initiative_bonus:+}, Passive Perception {passive_perception}, Proficiency Bonus {proficiency_bonus:+}",
        with(", temporary ", Some(temp_hp).filter(|n| **n > 0)),
    ));
    let dice = hit_dice.iter();
    lines.list(
        "Hit Point Dice left",
        dice.map(|d| format!("{} of {} d{}", d.remaining, d.max, d.die)),
    );
    let ability = |a: &AbilityLine| {
        format!(
            "{} {}, {:+}, save {:+}{}",
            word(a.ability),
            a.score,
            a.modifier,
            a.save_bonus,
            only(a.save_proficient, " (proficient)"),
        )
    };
    lines.list("Abilities", abilities.iter().map(ability));
    let skill = |s: &SkillLine| {
        let trained = match s.proficiency {
            ProficiencyLevel::None => "",
            ProficiencyLevel::Proficient => " (proficient)",
            ProficiencyLevel::Expertise => " (expertise)",
        };
        format!("{} {:+}{trained}", word(s.skill), s.bonus)
    };
    lines.list("Skills", skills.iter().map(skill));
}

fn state(lines: &mut Lines, sheet: &Sheet) {
    let Sheet {
        concentration,
        conditions,
        condition_sources,
        effects,
        exhaustion,
        life_state,
        death_saves,
        revealed,
        ..
    } = sheet;
    let saves = format!(
        ", death saving throws: {} successes, {} failures",
        death_saves.successes, death_saves.failures
    );
    let dying = death_saves.successes + death_saves.failures > 0;
    lines.0.push(format!(
        "State: {}{}{}",
        word(life_state),
        with(", Exhaustion ", Some(exhaustion).filter(|n| **n > 0)),
        only(dying, &saves),
    ));
    let laid = |condition| {
        let by = condition_sources
            .iter()
            .filter(|s| s.condition == condition);
        let by: Vec<&str> = by.map(|s| s.by.0.as_str()).collect();
        with(" from ", (!by.is_empty()).then(|| by.join(" and ")))
    };
    lines.list(
        "Conditions",
        conditions
            .iter()
            .map(|c| format!("{}{}", word(c), laid(*c))),
    );
    lines.list(
        "Effects",
        effects.iter().map(|e| {
            let compelled = e.compelled.as_ref().map(word);
            format!(
                "{} from {}{}",
                e.name,
                e.source.0,
                with(", compelled ", compelled)
            )
        }),
    );
    lines.list(
        "Concentrating on",
        concentration.iter().map(|c| c.spell.clone()),
    );
    lines.list("Known of others", revealed.iter().map(word));
}

fn magic(lines: &mut Lines, sheet: &Sheet) {
    let Sheet {
        spell_slots,
        spellcasting,
        spells,
        can_change_spells,
        ..
    } = sheet;
    lines.list(
        "Spellcasting",
        spellcasting.iter().map(|c| {
            format!(
                "{} by {}, save_dc {}, attack {:+}",
                c.class,
                word(c.ability),
                c.save_dc,
                c.attack_bonus
            )
        }),
    );
    lines.list(
        "Spell slots left",
        spell_slots
            .iter()
            .map(|s| format!("level {}: {} of {}", s.level, s.remaining, s.max)),
    );
    let spell = |s: &SpellLine| {
        let level = match s.level {
            0 => "cantrip".into(),
            level => format!("level {level}"),
        };
        format!(
            "Spell {}, {level}{}{}{}",
            s.name,
            only(!s.prepared, ", NOT prepared"),
            only(s.concentration, ", Concentration"),
            with(": ", s.summary.as_ref()),
        )
    };
    lines.0.extend(spells.iter().map(spell));
    if *can_change_spells {
        lines
            .0
            .push("Its prepared spells can be changed now".into());
    }
}

fn goods(lines: &mut Lines, sheet: &Sheet) {
    let Sheet {
        resources,
        equipment,
        features,
        tools,
        purse,
        xp,
        ..
    } = sheet;
    let resource = |r: &ResourcePool| {
        let back = match r.recharge {
            Recharge::Turn => "back every turn",
            Recharge::ShortRest => "back after a Short or Long Rest",
            Recharge::LongRest => "back after a Long Rest",
            Recharge::Never => "never back by itself",
        };
        let short = r.short_rest_regain;
        format!(
            "{} {} of {}, {back}{}",
            r.name,
            r.remaining,
            r.max,
            with(", after a Short Rest ", short)
        )
    };
    lines.list("Uses left", resources.iter().map(resource));
    lines.list("Carries", equipment.iter().map(item));
    lines
        .0
        .extend(features.iter().map(|f| format!("Feature {}", feature(f))));
    lines.list("Tools", tools.iter().map(|t| t.name.clone()));
    let coins = &purse.coins;
    let coins = [
        (coins.pp, "PP"),
        (coins.gp, "GP"),
        (coins.ep, "EP"),
        (coins.sp, "SP"),
        (coins.cp, "CP"),
    ];
    let held: Vec<String> = coins
        .iter()
        .filter(|(n, _)| *n > 0)
        .map(|(n, coin)| format!("{n} {coin}"))
        .collect();
    lines.0.push(if held.is_empty() {
        "Purse: empty".into()
    } else {
        format!("Purse: {} ({} CP in all)", held.join(", "), purse.total_cp)
    });
    lines.list(
        "Experience Points",
        xp.iter().map(|xp| {
            format!(
                "{}{}{}",
                xp.points,
                with(", next level at ", xp.next_level),
                only(xp.can_level_up, ", can level up now")
            )
        }),
    );
}

/// A thing it carries, with its id where the name doesn't say it: a tool names a thing by id.
fn item(item: &ItemLine) -> String {
    let ItemLine {
        id,
        name,
        quantity,
        equipped,
        attunement,
        charges,
        mastery,
    } = item;
    let own_id = name.to_lowercase().replace(' ', "_") != *id;
    format!(
        "{name}{}{}{}{}{}{}",
        with(" ", own_id.then(|| format!("[{id}]"))),
        with(" x", Some(quantity).filter(|n| **n != 1)),
        only(*equipped, ", equipped"),
        with(", attunement ", attunement.map(word)),
        with(
            ", charges ",
            charges.map(|c| format!("{} of {}", c.left, c.max))
        ),
        with(", mastery ", mastery.as_ref().map(feature)),
    )
}

fn feature(feature: &FeatureLine) -> String {
    let FeatureLine {
        id: _,
        name,
        summary,
    } = feature;
    format!("{name}{}", with(": ", summary.as_ref()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use nat20_api_contract::Condition;
    use serde_json::Value;
    use std::collections::BTreeSet;

    /// What the lines say something of.
    const SAID: [&str; 37] = [
        "abilities",
        "ac",
        "can_change_spells",
        "class",
        "concentration",
        "condition_sources",
        "conditions",
        "death_saves",
        "effects",
        "equipment",
        "exhaustion",
        "features",
        "form",
        "handle",
        "hit_dice",
        "hp",
        "hp_max",
        "initiative_bonus",
        "level",
        "life_state",
        "name",
        "passive_perception",
        "proficiency_bonus",
        "purse",
        "resources",
        "revealed",
        "side",
        "skills",
        "species",
        "speed_ft",
        "spell_slots",
        "spellcasting",
        "spells",
        "subclass",
        "temp_hp",
        "tools",
        "xp",
    ];

    /// Every sheet in the engine's recorded games.
    fn sheets() -> Vec<Sheet> {
        let fixtures = concat!(env!("CARGO_MANIFEST_DIR"), "/../../contract/fixtures");
        let mut sheets = Vec::new();
        for file in std::fs::read_dir(fixtures).expect("the fixtures") {
            let path = file.expect("a file").path();
            if path.extension().is_none_or(|e| e != "jsonl") {
                continue;
            }
            for line in std::fs::read_to_string(path).expect("text").lines() {
                let line: Value = serde_json::from_str(line).unwrap_or_default();
                if let Some(sheet) = line.pointer("/response/result/sheet") {
                    sheets.push(serde_json::from_value(sheet.clone()).expect("a sheet"));
                }
            }
        }
        sheets
    }

    #[test]
    fn every_part_of_a_sheet_has_its_line() {
        let schema = include_str!("../../../generated/nat20-api.schema.json");
        let schema: Value = serde_json::from_str(schema).expect("the schema");
        let fields = schema.pointer("/$defs/Sheet/properties");
        let fields = fields.and_then(Value::as_object);
        let fields: BTreeSet<&str> = fields.expect("fields").keys().map(String::as_str).collect();
        assert_eq!(fields, BTreeSet::from(SAID));
    }

    /// A sheet's lines hold what its JSON does and are at least a third shorter.
    #[test]
    fn a_sheet_reads_as_plain_lines() {
        let (mut lines, mut json) = (0, 0);
        for sheet in sheets() {
            let text = sheet_lines(&sheet);
            assert!(
                !text.contains(['{', '"']) || !sheet.revealed.is_empty() || {
                    sheet.effects.iter().any(|e| e.compelled.is_some())
                }
            );
            for thing in &sheet.equipment {
                assert!(text.contains(&thing.name), "{}: {text}", thing.id);
            }
            lines += text.len();
            json += serde_json::to_string(&sheet).expect("JSON").len();
        }
        assert!(lines * 3 < json * 2, "{lines} against {json}");
    }

    /// A character two creatures hold reads who both are: it has to break free of each.
    #[test]
    fn everyone_who_laid_a_condition_is_named() {
        let mut sheet = sheets().remove(0);
        let held = |by: &str| serde_json::json!({"condition": "grappled", "by": by});
        sheet.conditions = vec![Condition::Grappled, Condition::Prone];
        sheet.condition_sources = [held("goblin_1"), held("wolf_1")]
            .map(|held| serde_json::from_value(held).expect("a hold"))
            .into();
        let text = sheet_lines(&sheet);
        let line = text.lines().find(|l| l.starts_with("Conditions"));
        assert_eq!(
            line,
            Some("Conditions: grappled from goblin_1 and wolf_1; prone")
        );
    }

    #[test]
    fn a_things_id_is_told_when_its_name_does_not_say_it() {
        let mut thing: ItemLine = serde_json::from_value(serde_json::json!({
            "id": "potion_of_healing", "name": "Potion of Healing", "quantity": 2, "equipped": false
        }))
        .expect("a thing");
        assert_eq!(item(&thing), "Potion of Healing x2");
        thing.id = "healing".into();
        assert_eq!(item(&thing), "Potion of Healing [healing] x2");
    }
}
