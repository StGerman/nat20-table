//! `/sheet`, `/where` and `/map` at a Russian seat (AGT-98, design §4; TS
//! `game/src/table/seat-views.ts`, CON-53): rendered from the same fields as their English forms
//! in [`crate::view`].

use nat20_api_contract::{
    ClockView, LifeState, ProficiencyLevel, Sheet, SkillLine, State, WorldPlayer, WorldPosition,
};
use nat20_seat_contract::Language;

use crate::seat_lines::{SeatNames, ability_ru, purse_ru, watch_ru};
use crate::view::{MapForm, feet, pad_end, signed, wire};
use crate::words::{Seat, Ui, condition_ru, plural, skill_ru, titled};

fn life_ru(life: LifeState) -> &'static str {
    match life {
        LifeState::Conscious => "в сознании",
        LifeState::Unconscious => "без сознания",
        LifeState::Stable => "без сознания, но вне опасности",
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

fn class_ru(class: &str) -> Option<&'static str> {
    Some(match class {
        "fighter" => "воин",
        "cleric" => "жрец",
        "wizard" => "волшебник",
        "barbarian" => "варвар",
        "paladin" => "паладин",
        "rogue" => "плут",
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

fn feet_ru(n: i64) -> String {
    plural(n, "фут", "фута", "футов")
}

// DEPRECATED(CON-87): drop: Russian views (F08 dropped by Stas, 2026-12-11).
/// The human's own sheet for `/sheet`, in Russian, from the fields `format_sheet` reads (TS
/// `sheetRu`).
#[expect(clippy::too_many_lines, reason = "older than the limit, decision 0160")]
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
                    names.thing(&e.id, &e.name),
                    names.who(&e.source.0)
                )
            })
            .collect();
        status.push(format!("Действует: {}", list.join(", ")));
    }
    if !status.is_empty() {
        lines.push(status.join(" · "));
    }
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
    lines.push(format!("Качества: {}", abilities.join(" · ")));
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
            format!("{} (круг {}{hold})", names.thing(&s.id, &s.name), s.level)
        })
        .collect();
    if !cantrips.is_empty() {
        lines.push(format!("Простые заклинания: {}", cantrips.join(", ")));
    }
    if !levelled.is_empty() {
        lines.push(format!("Заклинания: {}", levelled.join(", ")));
    }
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
    lines.join("\n")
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
                    "- {} ({}): {}{}, {} от тебя",
                    names.person(&c.handle.0),
                    side(c.side),
                    health(c.health),
                    conditions(&c.conditions),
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
                    "- {} ({}): {}{}",
                    names.person(&c.handle.0),
                    side(c.side),
                    health(c.health),
                    conditions(&c.conditions)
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

// DEPRECATED(CON-87): drop: Russian views (F08 dropped by Stas, 2026-12-11).
/// `/map` in Russian: the way ahead in travel order, as [`crate::view::map_lines`] gives it in
/// English (TS `mapLinesRu`).
#[expect(clippy::too_many_lines, reason = "older than the limit, decision 0160")]
pub fn map_lines_ru(world: &WorldPlayer, names: &SeatNames, form: MapForm) -> Vec<String> {
    let wide = form == MapForm::Wide;
    let width = if wide { 26 } else { 20 };
    let name = |id: &str| {
        let known = world
            .places
            .iter()
            .find(|p| p.id == id)
            .map(|p| p.name.as_str());
        names.place(id, known)
    };
    let today = world.clock.day;
    let row = |left: &str, right: &str, width: usize| {
        if right.is_empty() {
            left.to_owned()
        } else {
            format!("{} {right}", pad_end(left, width))
        }
    };
    let escort = world.escort.as_ref().filter(|e| !e.done);
    let mut head = vec![
        format!("День {today}"),
        watch_ru(world.clock.watch).to_owned(),
    ];
    if let Some(e) = escort {
        head.push(format!("путь: {}", name(&e.destination)));
    }
    let mut lines = vec![head.join(" · "), String::new()];
    let here = match &world.at {
        WorldPosition::At { place } => Some(place.as_str()),
        WorldPosition::OnRoad { .. } => None,
    };
    let miles = |n: u32| plural(n.into(), "миля", "мили", "миль");
    let leg_time = |minutes: u32, nights: u32| {
        if nights == 0 {
            travel_time_ru(minutes)
        } else {
            format!("{}, {} в пути", travel_time_ru(minutes), nights_ru(nights))
        }
    };
    match (&world.at, here) {
        (_, Some(here)) => lines.push(row(&format!("▶ {}", name(here)), "ты здесь", width)),
        (WorldPosition::OnRoad { miles_left, .. }, None) => {
            lines.push(format!("▶ в пути, до конца дороги {}", miles(*miles_left)));
        }
        _ => {}
    }
    let trip = world.trip.as_ref();
    let complete = trip.is_some_and(|t| t.complete);
    let mut on_route: std::collections::HashSet<&str> = here.into_iter().collect();
    let legs = trip.map_or(&[][..], |t| t.legs.as_slice());
    for (i, leg) in legs.iter().enumerate() {
        let last = i == legs.len() - 1;
        lines.push(row(
            &format!("│ {}", miles(leg.miles)),
            &leg_time(leg.minutes, leg.nights),
            if wide { 38 } else { 20 },
        ));
        let mark = if last && complete { "◎" } else { "●" };
        let ends = if last && complete {
            " · подряд кончается"
        } else {
            ""
        };
        lines.push(row(
            &format!("{mark} {}", name(&leg.to)),
            &format!("прибытие: {}{ends}", arrival_ru(&leg.arrives, today)),
            width,
        ));
        on_route.insert(&leg.to);
    }
    if trip.is_some_and(|t| !t.complete) {
        lines.push("│ … а дальше дорогами, которых ты ещё не знаешь".into());
    }
    if let Some(last_leg) = legs.last() {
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
        lines.push(String::new());
        lines.push(format!(
            "осталось {} · {} в дороге",
            miles(total),
            travel_time_ru(minutes)
        ));
        lines.push(if complete {
            when
        } else {
            "дальше путь тебе незнаком".into()
        });
    }
    let taken: std::collections::HashSet<&str> = legs.iter().map(|l| l.road.as_str()).collect();
    let mut off: Vec<(String, u32, String)> = Vec::new();
    let from = |place: &str| {
        if Some(place) == here {
            "отсюда".to_owned()
        } else {
            format!("от: {}", name(place))
        }
    };
    let time_tail = |reach: Option<&nat20_api_contract::ReachView>| {
        reach
            .map(|x| leg_time(x.minutes, x.nights))
            .map_or(String::new(), |t| format!("   {t}"))
    };
    for r in &world.roads {
        if taken.contains(r.id.as_str()) {
            continue;
        }
        for (a, b) in [(&r.from, &r.to), (&r.to, &r.from)] {
            if !on_route.contains(a.as_str()) || (on_route.contains(b.as_str()) && a == &r.to) {
                continue;
            }
            let right = format!(
                "{} {}{}",
                miles(r.miles),
                from(a),
                time_tail(r.reach.as_ref())
            );
            off.push((name(b), r.miles, right));
        }
    }
    for r in &world.unexplored {
        if !on_route.contains(r.from.as_str()) {
            continue;
        }
        let right = format!(
            "{} {}{}",
            miles(r.miles),
            from(&r.from),
            time_tail(r.reach.as_ref())
        );
        off.push(("? незнакомая дорога".into(), r.miles, right));
    }
    if !off.is_empty() {
        lines.push(String::new());
        lines.push(if legs.is_empty() {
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
