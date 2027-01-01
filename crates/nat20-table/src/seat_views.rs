//! `/sheet`, `/where` and `/map` at a Russian seat (AGT-98, design §4; TS
//! `game/src/table/seat-views.ts`, CON-53): rendered from the same fields as their English forms
//! in [`crate::view`].

use std::collections::HashSet;

use nat20_api_contract::{
    Bond, ClockView, InPlainSight, LifeState, ProficiencyLevel, ReachView, Sheet, SkillLine, State,
    TripLegView, WorldPlayer, WorldPosition,
};
use nat20_seat_contract::Language;

use crate::seat_lines::{SeatNames, ability_ru, purse_ru, watch_ru};
use crate::view::{MapForm, feet, row, signed, wire};
use crate::words::{Seat, Ui, condition_ru, plural, skill_ru, titled};

fn life_ru(life: LifeState) -> &'static str {
    match life {
        LifeState::Conscious => "в сознании",
        LifeState::Unconscious => "без сознания",
        LifeState::Stable => "без сознания, но вне опасности",
        LifeState::KnockedOut => "без сознания, но дышит",
        LifeState::Dead => "погиб",
    }
}

fn recharge_ru(recharge: &str) -> &str {
    match recharge {
        "turn" => "каждый ход",
        "short_rest" => "после короткого привала",
        "long_rest" => "после ночного отдыха",
        "never" => "не возвращается",
        other => other,
    }
}

/// A class's Russian name, by its short id.
pub(crate) fn class_ru(class: &str) -> Option<&'static str> {
    Some(match class {
        "fighter" => "воин",
        "cleric" => "жрец",
        "wizard" => "волшебник",
        "barbarian" => "варвар",
        "paladin" => "паладин",
        "rogue" => "плут",
        "bard" => "бард",
        "druid" => "друид",
        "monk" => "монах",
        "ranger" => "следопыт",
        "sorcerer" => "чародей",
        "warlock" => "колдун",
        _ => return None,
    })
}

fn species_ru(species: &str) -> Option<&'static str> {
    Some(match species {
        "human" => "человек",
        "dwarf" => "дварф",
        "elf" => "эльф",
        "halfling" => "полурослик",
        "dragonborn" => "драконорождённый",
        _ => return None,
    })
}

pub(crate) fn feet_ru(n: i64) -> String {
    plural(n, "фут", "фута", "футов")
}

// DEPRECATED(CON-87): drop: Russian views (F08 dropped by Stas, 2026-12-11).
/// The human's own sheet for `/sheet`, in Russian, from the fields `format_sheet` reads (TS
/// `sheetRu`).
pub fn sheet_ru(sheet: &Sheet, names: &SeatNames) -> String {
    let class = sheet
        .class
        .as_deref()
        .filter(|c| !c.is_empty())
        .map_or(String::new(), |c| {
            let last = c.rsplit('.').next().unwrap_or(c);
            class_ru(last).map_or_else(|| c.to_owned(), str::to_owned)
        });
    let species = species_ru(&sheet.species.to_lowercase())
        .map_or_else(|| sheet.species.clone(), str::to_owned);
    let kind: Vec<&str> = [species.as_str(), class.as_str()]
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect();
    let level = sheet
        .level
        .filter(|l| *l > 0)
        .map_or(String::new(), |l| format!(", уровень {l}"));
    let temp = if sheet.temp_hp > 0 {
        format!(", и ещё {} сверху", sheet.temp_hp)
    } else {
        String::new()
    };
    let mut lines = vec![
        format!(
            "{}: {}{level}",
            names.person(&sheet.handle.0),
            kind.join(", ")
        ),
        format!(
            "Здоровье {} из {}{temp} · Защита {} · Шаг за ход {} · Порядок в бою {} · Мастерство {} · Внимательность без броска {}",
            sheet.hp,
            sheet.hp_max,
            sheet.ac,
            feet_ru(sheet.speed_ft.into()),
            signed(sheet.initiative_bonus.into()),
            signed(sheet.proficiency_bonus.into()),
            sheet.passive_perception
        ),
    ];
    if let Some(xp) = &sheet.xp {
        lines.push(if xp.can_level_up {
            format!("Опыт: {}. Хватает на новый уровень.", xp.points)
        } else {
            let next = xp
                .next_level
                .map_or(String::new(), |n| format!(", следующий уровень на {n}"));
            format!("Опыт: {}{next}.", xp.points)
        });
    }
    let c = &sheet.purse.coins;
    let purse = purse_ru(c.pp, c.gp, c.ep, c.sp, c.cp);
    lines.push(if purse.is_empty() {
        "Кошелёк пуст.".into()
    } else {
        format!("Кошелёк: {purse}.")
    });
    if sheet.life_state != LifeState::Conscious {
        lines.push(format!(
            "Ты {}. Борьба со смертью: удач {}, неудач {}.",
            life_ru(sheet.life_state),
            sheet.death_saves.successes,
            sheet.death_saves.failures
        ));
    }
    if let Some(form) = &sheet.form {
        lines.push(crate::beasts::sheet_line(form, names.language));
    }
    let status = status_ru(sheet, names);
    if !status.is_empty() {
        lines.push(status.join(" · "));
    }
    lines.extend(crate::revealed_lines::sheet_lines(
        &sheet.revealed,
        |id| names.person(id),
        names.language,
    ));
    lines.extend(skills_ru(sheet));
    lines.extend(spells_ru(sheet, names));
    lines.extend(kit_ru(sheet, names));
    lines.join("\n")
}

/// What holds the character now: conditions, exhaustion, concentration and effects.
fn status_ru(sheet: &Sheet, names: &SeatNames) -> Vec<String> {
    let mut status: Vec<String> = Vec::new();
    if !sheet.conditions.is_empty() {
        let list: Vec<&str> = sheet.conditions.iter().map(|c| condition_ru(*c)).collect();
        status.push(format!("Состояние: {}", list.join(", ")));
    }
    if sheet.exhaustion > 0 {
        status.push(format!("Усталость: {}", sheet.exhaustion));
    }
    if let Some(c) = &sheet.concentration {
        status.push(format!(
            "Удерживаешь заклинание: {}",
            names.thing(&c.spell, &titled(&c.spell))
        ));
    }
    if !sheet.effects.is_empty() {
        let list: Vec<String> = sheet
            .effects
            .iter()
            .map(|e| {
                format!(
                    "{} (от: {})",
                    names.effect(&e.id, &e.name),
                    names.who(&e.source.0)
                )
            })
            .collect();
        status.push(format!("Действует: {}", list.join(", ")));
    }
    status
}

/// The abilities, then the skills, the trained ones apart.
fn skills_ru(sheet: &Sheet) -> Vec<String> {
    let abilities: Vec<String> = sheet
        .abilities
        .iter()
        .map(|a| {
            let trained = if a.save_proficient {
                ", обучены"
            } else {
                ""
            };
            format!(
                "{} {} ({}; устоять {}{trained})",
                ability_ru(a.ability),
                a.score,
                signed(a.modifier.into()),
                signed(a.save_bonus.into())
            )
        })
        .collect();
    let mut lines = vec![format!("Качества: {}", abilities.join(" · "))];
    let skill = |s: &SkillLine| {
        let master = if s.proficiency == ProficiencyLevel::Expertise {
            " (мастер)"
        } else {
            ""
        };
        format!("{} {}{master}", skill_ru(s.skill), signed(s.bonus.into()))
    };
    let trained: Vec<String> = sheet
        .skills
        .iter()
        .filter(|s| s.proficiency != ProficiencyLevel::None)
        .map(skill)
        .collect();
    if !trained.is_empty() {
        lines.push(format!("Чему обучены: {}", trained.join(", ")));
    }
    let other: Vec<String> = sheet
        .skills
        .iter()
        .filter(|s| s.proficiency == ProficiencyLevel::None)
        .map(skill)
        .collect();
    lines.push(format!("Остальные навыки: {}", other.join(", ")));
    lines
}

/// Spellcasting: the numbers, the slots and the spells.
fn spells_ru(sheet: &Sheet, names: &SeatNames) -> Vec<String> {
    let mut lines = Vec::new();
    for line in &sheet.spellcasting {
        lines.push(format!(
            "Колдовство ({}): удар заклинанием {}, устоять против твоих чар {}",
            ability_ru(line.ability),
            signed(line.attack_bonus.into()),
            line.save_dc
        ));
    }
    if !sheet.spell_slots.is_empty() {
        let slots: Vec<String> = sheet
            .spell_slots
            .iter()
            .map(|s| format!("круг {}: {} из {}", s.level, s.remaining, s.max))
            .collect();
        lines.push(format!("Ячейки заклинаний: {}", slots.join(", ")));
    }
    let cantrips: Vec<String> = sheet
        .spells
        .iter()
        .filter(|s| s.level == 0)
        .map(|s| names.thing(&s.id, &s.name))
        .collect();
    let levelled: Vec<String> = sheet
        .spells
        .iter()
        .filter(|s| s.level > 0)
        .map(|s| {
            let hold = if s.concentration {
                ", удерживать"
            } else {
                ""
            };
            let ready = if s.prepared {
                ""
            } else {
                ", в книге заклинаний, не наготове"
            };
            format!(
                "{} (круг {}{hold}{ready})",
                names.thing(&s.id, &s.name),
                s.level
            )
        })
        .collect();
    if !cantrips.is_empty() {
        lines.push(format!("Простые заклинания: {}", cantrips.join(", ")));
    }
    if !levelled.is_empty() {
        lines.push(format!("Заклинания: {}", levelled.join(", ")));
    }
    if sheet.can_change_spells {
        lines.push(
            "Этим утром можно сменить заклинания, которые держишь наготове, пока вы не в пути и не в бою.".into(),
        );
    }
    lines
}

/// Limited uses, Hit Point Dice, equipment and features.
fn kit_ru(sheet: &Sheet, names: &SeatNames) -> Vec<String> {
    let mut lines = Vec::new();
    if !sheet.resources.is_empty() {
        let uses: Vec<String> = sheet
            .resources
            .iter()
            .map(|r| {
                let regain = r
                    .short_rest_regain
                    .filter(|n| *n > 0)
                    .map_or(String::new(), |n| {
                        format!("; короткий привал возвращает {n}")
                    });
                format!(
                    "{} {} из {} ({}{regain})",
                    names.thing(&r.id, &r.name),
                    r.remaining,
                    r.max,
                    recharge_ru(&wire(&r.recharge))
                )
            })
            .collect();
        lines.push(format!("Ограниченные силы: {}", uses.join(", ")));
    }
    if !sheet.hit_dice.is_empty() {
        let dice: Vec<String> = sheet
            .hit_dice
            .iter()
            .map(|d| format!("{} из {}", d.remaining, d.max))
            .collect();
        lines.push(format!("Кости здоровья для привала: {}", dice.join(", ")));
    }
    if !sheet.equipment.is_empty() {
        let items: Vec<String> = sheet
            .equipment
            .iter()
            .map(|i| {
                let many = if i.quantity > 1 {
                    format!(" ×{}", i.quantity)
                } else {
                    String::new()
                };
                let worn = if i.equipped {
                    " (в руках или на себе)"
                } else {
                    ""
                };
                format!("{}{many}{worn}", names.thing(&i.id, &i.name))
            })
            .collect();
        lines.push(format!("Снаряжение: {}", items.join(", ")));
    }
    if !sheet.features.is_empty() {
        let list: Vec<String> = sheet
            .features
            .iter()
            .map(|f| names.thing(&f.id, &f.name))
            .collect();
        lines.push(format!("Умения: {}", list.join(", ")));
    }
    lines
}

/// What anyone sees on a creature (API-118, API-124), in words that fit any gender; who tied it
/// up is the log's to say.
fn seen_ru(seen: &[InPlainSight]) -> String {
    seen.iter()
        .map(|s| match s {
            InPlainSight::Burning => ", в огне",
            InPlainSight::Bound {
                with: Bond::Rope, ..
            } => ", в верёвках",
            InPlainSight::Bound {
                with: Bond::Manacles,
                ..
            } => ", в кандалах",
            InPlainSight::BrokenLeg => ", со сломанной ногой",
            InPlainSight::Sick => ", болезнь",
        })
        .collect()
}

// DEPRECATED(CON-87): drop: Russian views (F08 dropped by Stas, 2026-12-11).
/// `/where` in Russian: who is around, how they are, how far, and the places of the scene (TS
/// `stateRu`).
pub fn state_ru(state: &State, names: &SeatNames) -> String {
    let side = |s| Seat(Language::Ru).side(s);
    let health = |h| Ui(Language::Ru).panel().health(h);
    let conditions = |list: &[nat20_api_contract::Condition]| {
        if list.is_empty() {
            String::new()
        } else {
            let names: Vec<&str> = list.iter().map(|c| condition_ru(*c)).collect();
            format!(", {}", names.join(", "))
        }
    };
    let mut lines: Vec<String> = Vec::new();
    let round = match state {
        State::Player { round, .. } | State::Dm { round, .. } => *round,
    };
    if let Some(r) = round.filter(|r| *r > 0) {
        lines.push(format!("Бой, раунд {r}."));
    }
    match state {
        State::Player {
            me,
            others,
            anchors,
            world,
            ..
        } => {
            lines.push(format!(
                "Ты: {}, здоровье {} из {}.",
                names.person(&me.handle.0),
                me.hp,
                me.hp_max
            ));
            for c in others {
                lines.push(format!(
                    "- {} ({}): {}{}{}, {} от тебя",
                    names.person(&c.handle.0),
                    side(c.side),
                    health(c.health),
                    conditions(&c.conditions),
                    seen_ru(&c.in_plain_sight),
                    feet_ru(feet(c.distance_ft))
                ));
            }
            if !anchors.is_empty() {
                let list: Vec<String> = anchors
                    .iter()
                    .map(|a| {
                        format!(
                            "{} ({})",
                            names.anchor(&a.id, &a.name),
                            feet_ru(feet(a.distance_ft))
                        )
                    })
                    .collect();
                lines.push(format!("Места: {}.", list.join("; ")));
            }
            if let Some(world) = world {
                lines.push(String::new());
                lines.extend(map_lines_ru(world, names, MapForm::Wide));
            }
        }
        State::Dm {
            creatures, anchors, ..
        } => {
            for c in creatures {
                lines.push(format!(
                    "- {} ({}): {}{}{}",
                    names.person(&c.handle.0),
                    side(c.side),
                    health(c.health),
                    conditions(&c.conditions),
                    seen_ru(&c.in_plain_sight)
                ));
            }
            if !anchors.is_empty() {
                let list: Vec<String> = anchors
                    .iter()
                    .map(|a| names.anchor(&a.id, &a.name))
                    .collect();
                lines.push(format!("Места: {}.", list.join("; ")));
            }
        }
    }
    lines.join("\n")
}

/// Time on the move in Russian words: «меньше получаса», «около часа», «около 5 часов». Never
/// minutes.
fn travel_time_ru(minutes: u32) -> String {
    if minutes < 30 {
        return "меньше получаса".into();
    }
    if minutes < 60 {
        return "меньше часа".into();
    }
    let hours = f64::round(f64::from(minutes) / 60.0) as i64;
    if hours == 1 {
        "около часа".into()
    } else {
        format!("около {}", plural(hours, "часа", "часов", "часов"))
    }
}

fn arrival_ru(arrives: &ClockView, today: u32) -> String {
    let watch = watch_ru(arrives.watch);
    if arrives.day == today {
        watch.to_owned()
    } else if arrives.day == today + 1 {
        format!("завтра, {watch}")
    } else {
        format!("день {}, {watch}", arrives.day)
    }
}

fn nights_ru(nights: u32) -> String {
    if nights == 1 {
        "одна ночь".into()
    } else {
        plural(nights.into(), "ночь", "ночи", "ночей")
    }
}

/// What every part of the Russian map reads: the world, the words, and the way ahead.
struct Sketch<'a> {
    world: &'a WorldPlayer,
    names: &'a SeatNames,
    wide: bool,
    /// Where the right half of a row starts.
    width: usize,
    /// The place the caravan is at; `None` on the road.
    here: Option<&'a str>,
    /// The legs of the route the party knows.
    legs: &'a [TripLegView],
    /// Whether they reach the destination.
    complete: bool,
}

impl Sketch<'_> {
    fn name(&self, id: &str) -> String {
        let known = self.world.places.iter().find(|p| p.id == id);
        self.names.place(id, known.map(|p| p.name.as_str()))
    }

    /// One leg of the route: the road, then the stop it ends at.
    fn leg_rows(&self, leg: &TripLegView, last: bool) -> [String; 2] {
        let ends_here = last && self.complete;
        let mark = if ends_here { "◎" } else { "●" };
        let ends = if ends_here {
            " · подряд кончается"
        } else {
            ""
        };
        let when = arrival_ru(&leg.arrives, self.world.clock.day);
        [
            row(
                &format!("│ {}", miles_ru(leg.miles)),
                &leg_time_ru(leg.minutes, leg.nights),
                if self.wide { 38 } else { 20 },
            ),
            row(
                &format!("{mark} {}", self.name(&leg.to)),
                &format!("прибытие: {when}{ends}"),
                self.width,
            ),
        ]
    }

    /// The whole way left: its miles, its time on the road and when the caravan is there.
    fn way_left(&self, last_leg: &TripLegView) -> [String; 3] {
        let (legs, today) = (self.legs, self.world.clock.day);
        let total: u32 = legs.iter().map(|l| l.miles).sum();
        let nights: u32 = legs.iter().map(|l| l.nights).sum();
        let minutes: u32 = legs.iter().map(|l| l.minutes).sum();
        let when = if nights == 0 && last_leg.arrives.day == today {
            "там к ночи".to_owned()
        } else {
            format!(
                "{} в пути, прибытие: {}",
                nights_ru(nights),
                arrival_ru(&last_leg.arrives, today)
            )
        };
        [
            String::new(),
            format!(
                "осталось {} · {} в дороге",
                miles_ru(total),
                travel_time_ru(minutes)
            ),
            if self.complete {
                when
            } else {
                "дальше путь тебе незнаком".into()
            },
        ]
    }

    /// Off the route: every road from a place on it that the route doesn't take, each with its
    /// miles and its words.
    fn off_route(&self) -> Vec<(String, u32, String)> {
        let taken: HashSet<&str> = self.legs.iter().map(|l| l.road.as_str()).collect();
        let on_route: HashSet<&str> = self
            .here
            .into_iter()
            .chain(self.legs.iter().map(|l| l.to.as_str()))
            .collect();
        let mut off = Vec::new();
        for r in &self.world.roads {
            if taken.contains(r.id.as_str()) {
                continue;
            }
            for (a, b) in [(&r.from, &r.to), (&r.to, &r.from)] {
                if !on_route.contains(a.as_str()) || (on_route.contains(b.as_str()) && a == &r.to) {
                    continue;
                }
                let right = self.road_words(r.miles, a, r.reach.as_ref());
                off.push((self.name(b), r.miles, right));
            }
        }
        for r in &self.world.unexplored {
            if on_route.contains(r.from.as_str()) {
                let right = self.road_words(r.miles, &r.from, r.reach.as_ref());
                off.push(("? незнакомая дорога".into(), r.miles, right));
            }
        }
        off
    }

    /// A road's miles, where it starts and the time it takes, when the engine worked it out.
    fn road_words(&self, miles: u32, from: &str, reach: Option<&ReachView>) -> String {
        let from = if Some(from) == self.here {
            "отсюда".to_owned()
        } else {
            format!("от: {}", self.name(from))
        };
        let time = reach.map_or(String::new(), |x| {
            format!("   {}", leg_time_ru(x.minutes, x.nights))
        });
        format!("{} {from}{time}", miles_ru(miles))
    }
}

fn miles_ru(n: u32) -> String {
    plural(n.into(), "миля", "мили", "миль")
}

fn leg_time_ru(minutes: u32, nights: u32) -> String {
    if nights == 0 {
        travel_time_ru(minutes)
    } else {
        format!("{}, {} в пути", travel_time_ru(minutes), nights_ru(nights))
    }
}

// DEPRECATED(CON-87): drop: Russian views (F08 dropped by Stas, 2026-12-11).
/// `/map` in Russian: the way ahead in travel order, as [`crate::view::map_lines`] gives it in
/// English (TS `mapLinesRu`).
pub fn map_lines_ru(world: &WorldPlayer, names: &SeatNames, form: MapForm) -> Vec<String> {
    let wide = form == MapForm::Wide;
    let width = if wide { 26 } else { 20 };
    let map = Sketch {
        world,
        names,
        wide,
        width,
        here: match &world.at {
            WorldPosition::At { place } => Some(place.as_str()),
            WorldPosition::OnRoad { .. } => None,
        },
        legs: world.trip.as_ref().map_or(&[][..], |t| &t.legs),
        complete: world.trip.as_ref().is_some_and(|t| t.complete),
    };
    let mut head = vec![
        format!("День {}", world.clock.day),
        watch_ru(world.clock.watch).to_owned(),
    ];
    if let Some(e) = world.escort.as_ref().filter(|e| !e.done) {
        head.push(format!("путь: {}", map.name(&e.destination)));
    }
    let mut lines = vec![head.join(" · "), String::new()];
    lines.push(match &world.at {
        WorldPosition::At { place } => row(&format!("▶ {}", map.name(place)), "ты здесь", width),
        WorldPosition::OnRoad { miles_left, .. } => {
            format!("▶ в пути, до конца дороги {}", miles_ru(*miles_left))
        }
    });
    for (i, leg) in map.legs.iter().enumerate() {
        lines.extend(map.leg_rows(leg, i == map.legs.len() - 1));
    }
    if world.trip.is_some() && !map.complete {
        lines.push("│ … а дальше дорогами, которых ты ещё не знаешь".into());
    }
    if let Some(last_leg) = map.legs.last() {
        lines.extend(map.way_left(last_leg));
    }
    let mut off = map.off_route();
    if !off.is_empty() {
        lines.push(String::new());
        lines.push(if map.legs.is_empty() {
            "ДОРОГИ ОТСЮДА".into()
        } else {
            "В СТОРОНЕ ОТ ПУТИ".into()
        });
        off.sort_by_key(|o| o.1);
        for (label, _, right) in off {
            lines.push(row(&format!("  {label}"), &right, width));
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_russian_state_names_what_is_seen_on_a_creature() {
        let seen = [
            InPlainSight::BrokenLeg,
            InPlainSight::Bound {
                by: None,
                with: Bond::Rope,
            },
            InPlainSight::Burning,
            InPlainSight::Sick,
        ];
        let words = ", со сломанной ногой, в верёвках, в огне, болезнь";
        assert_eq!(seen_ru(&seen), words);
        assert_eq!(seen_ru(&[]), "");
    }
}
