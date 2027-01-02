//! The seat's own words in the run's language (TS `game/src/table/words.ts`, AGT-98; CON-53): the
//! lines the table itself writes for the human's seat, never the Narrator's or the engine's.
//! [`Seat`] holds the card, the move pick, the road and the run's end; [`Ui`] the labels, prompt
//! hints and panel; [`refused_line`] and [`refused_ru`] say why the engine refused a pick. Every
//! enum is matched whole, so a new reason, condition or skill fails the build, as a new key fails
//! `tsc` in TS. The frozen page's own labels (`UI_WORDS.page`, `helpText`) stay in TS and leave
//! with it (design §5.5). `game/test/words-parity.test.ts` holds every line against the TS words.

use nat20_api_contract::{Condition, ErrorCode, HealthBand, LifeState, RejectReason, Side, Skill};
use nat20_seat_contract::{GoPurpose, GoReach, Language};
use serde::{Deserialize, Serialize};

// DEPRECATED(CON-87): drop down to `numbers`: helpers of the seat's sentences (N22 dropped by Stas,
// 2026-12-11).
/// How a run stopped before its story ended (TS `StopKind`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StopKind {
    /// The run's time limit.
    TimeLimit,
    /// The story stopped moving.
    Stalled,
    /// The ChatGPT plan's limit.
    UsageLimit,
    /// The phone was signed out.
    Login,
    /// The connection went.
    Offline,
    /// Stopped on the computer.
    Operator,
    /// The program failed.
    Crash,
}

/// A count with its Russian word (TS `plural`): 1 золотой, 2 золотых, 5 золотых; 1 день, 2 дня,
/// 5 дней. A negative count takes its form as JS's `%` gives it.
pub fn plural(count: i64, one: &str, few: &str, many: &str) -> String {
    // JS `%` keeps the dividend's sign, as Rust's does.
    let (ten, hundred) = (count % 10, count % 100);
    let word = if ten == 1 && hundred != 11 {
        one
    } else if (2..=4).contains(&ten) && !(12..=14).contains(&hundred) {
        few
    } else {
        many
    };
    format!("{count} {word}")
}

/// An id as the human reads it (TS `titled` in `view.ts`): `animal_handling` is "Animal
/// Handling", `potion_of_healing` is "Potion of Healing".
pub fn titled(id: &str) -> String {
    id.split(['_', '.'])
        .enumerate()
        .map(|(i, w)| {
            if i > 0 && w == "of" {
                return w.to_string();
            }
            let mut chars = w.chars();
            chars
                .next()
                .map_or_else(String::new, |c| c.to_uppercase().chain(chars).collect())
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// An engine id as it crosses the wire: `animal_handling`.
fn wire_id<T: Serialize>(value: T) -> String {
    match serde_json::to_value(value) {
        Ok(serde_json::Value::String(id)) => id,
        _ => String::new(),
    }
}

/// `1 or 2` (`1 или 2`) up to two choices, else `1 to n` (`от 1 до n`).
fn numbers(count: i64, or: &str, to: &str) -> String {
    if count <= 2 {
        (1..=count)
            .map(|i| i.to_string())
            .collect::<Vec<_>>()
            .join(or)
    } else {
        format!("{to}{count}")
    }
}

/// The table's lines at the seat (TS `SEAT_WORDS`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Seat(pub Language);

impl Seat {
    fn pick(self, en: &'static str, ru: &'static str) -> &'static str {
        match self.0 {
            Language::En => en,
            Language::Ru => ru,
        }
    }

    fn ru(self) -> bool {
        self.0 == Language::Ru
    }

    // DEPRECATED(AGT-164): drop down to `own_move_fell`: the own-move lines go (decision 0124); the
    // choice and vote words move to the app with the seat's sentences (N22).
    /// The card's last line, unnumbered: a player may answer in their own words.
    pub fn own_move_line(self) -> &'static str {
        self.pick(
            "Something else: say it in your own words.",
            "Или что-то своё: напиши своими словами.",
        )
    }
    /// The card list's heading.
    pub fn choices_title(self) -> &'static str {
        self.pick("Choices", "Выборы")
    }
    /// The card's prompt line.
    pub fn card_prompt(self) -> &'static str {
        self.pick(
            "A choice's number, or your own words.",
            "Номер выбора или своими словами.",
        )
    }
    /// The end of the line Enter takes.
    pub fn marked(self) -> &'static str {
        "(Enter)"
    }
    /// After the choice most of the others gave.
    pub fn others_choice(self) -> &'static str {
        self.pick("(the others' choice)", "(выбор остальных)")
    }
    /// An own move on the card, as a numbered choice.
    pub fn own_move_choice(self, mine: bool, name: &str, words: &str, skill: Skill) -> String {
        if self.ru() {
            let who = if mine {
                "Твой ход".to_string()
            } else {
                format!("{name} предлагает")
            };
            format!("{who}: «{words}» ({})", skill_ru(skill))
        } else {
            let who = if mine {
                "Your move".to_string()
            } else {
                format!("{name}'s move")
            };
            format!("{who}: \"{words}\" ({})", titled(&wire_id(skill)))
        }
    }
    /// After words a card took no move from: the card still waits.
    pub fn still_waits(self, count: i64) -> String {
        if self.ru() {
            format!("Дорога всё ещё ждёт твоего слова: выбор от 1 до {count} или своими словами.")
        } else {
            format!(
                "The road still waits for your word: a choice, 1 to {count}, or your own words."
            )
        }
    }
    /// After an own move that fell: tried and failed, or never tried. Never "you got it wrong".
    pub fn own_move_fell(self, tried: bool) -> &'static str {
        match (self.ru(), tried) {
            (false, true) => "It did not work. You can try another way, or pick from the list.",
            (false, false) => "It never came to that. You can try again, or pick from the list.",
            (true, true) => "Не получилось. Можно попробовать иначе или выбрать из списка.",
            (true, false) => {
                "До этого дело так и не дошло. Можно попробовать снова или выбрать из списка."
            }
        }
    }
    // DEPRECATED(CON-87): drop down to `aim_at`: the move menu's words; the app writes them (N22
    // dropped by Stas, 2026-12-11).
    /// The fight's move pick.
    pub fn move_menu(self) -> &'static str {
        self.pick("Move…", "Идти…")
    }
    /// The "Go" pick's title, on its first step (CON-111).
    pub fn go_title(self) -> &'static str {
        self.pick("Go. What for?", "Идти. Зачем?")
    }
    /// The first step as the back button of the second names it.
    pub fn go_back(self) -> &'static str {
        self.pick("What for", "Зачем")
    }
    /// What a walk is for.
    pub fn go_purpose(self, purpose: GoPurpose) -> &'static str {
        match purpose {
            GoPurpose::Foe => self.pick("At a foe", "К врагу"),
            GoPurpose::Friend => self.pick("Beside a friend", "К своим"),
            GoPurpose::Thing => self.pick("Behind something", "За чем-нибудь"),
            GoPurpose::StepBack => self.pick("Step back safely", "Отойти без удара в спину"),
            GoPurpose::WayOut => self.pick("To a way out", "К выходу"),
            GoPurpose::Spot => self.pick("Somewhere else", "Куда-то ещё"),
        }
    }
    /// What standing next to a foe is good for; `beside` is one next to the human already.
    pub fn next_to_foe(self, beside: bool) -> &'static str {
        if beside {
            self.pick("walk up to another one", "подойти к другому")
        } else {
            self.pick(
                "stand next to one, to strike",
                "встать рядом, чтобы ударить",
            )
        }
    }
    /// What standing next to a friend is good for.
    pub fn next_to_friend(self) -> &'static str {
        self.pick("shield them, hand a potion", "прикрыть, подать зелье")
    }
    /// The second step's title.
    pub fn go_which(self, purpose: GoPurpose) -> &'static str {
        match purpose {
            GoPurpose::Foe => self.pick("Which one?", "К какому?"),
            GoPurpose::Friend => self.pick("Beside whom?", "К кому?"),
            GoPurpose::Thing => self.pick("Behind what?", "Где встать?"),
            GoPurpose::StepBack => self.pick("Step back where?", "Куда отойти?"),
            GoPurpose::WayOut => self.pick("Which way out?", "К какому выходу?"),
            GoPurpose::Spot => self.pick("Where to?", "Куда?"),
        }
    }
    /// How a walk gets there this turn; `no_strike` is a run that spends the action.
    pub fn reach_line(self, reach: GoReach, no_strike: bool) -> &'static str {
        match (reach, no_strike) {
            (GoReach::Running, true) => {
                self.pick("running: no strike this turn", "бегом, без удара")
            }
            (GoReach::Running, false) => self.pick("running", "бегом"),
            (GoReach::PartWay, _) => self.pick("part of the way", "часть пути"),
            (GoReach::OnFoot, _) => self.pick("on foot", "шагом"),
        }
    }
    /// What stepping back safely costs.
    pub fn after_disengage(self, no_strike: bool) -> &'static str {
        if no_strike {
            self.pick(
                "but no strike this turn",
                "но ударить в этот ход уже не выйдет",
            )
        } else {
            self.pick("and you can still strike", "и ударить ещё успеешь")
        }
    }
    /// Stepping back safely where only one place is left to go.
    pub fn step_back_to(self, place: &str, no_strike: bool) -> String {
        if no_strike {
            let cost = self.pick("No strike this turn", "Ударить в этот ход уже не выйдет");
            format!("{place}. {cost}")
        } else {
            format!("{place}, {}", self.after_disengage(false))
        }
    }
    /// Where a creature stands, by the place's own name ("the woodpile", "by the wagon").
    pub fn stands_by(self, place: &str) -> String {
        let (own, word) = if self.ru() {
            ("у ", "рядом")
        } else {
            ("by ", "by")
        };
        if place.starts_with(own) {
            place.to_owned()
        } else {
            format!("{word} {place}")
        }
    }
    /// A friend at 0 Hit Points.
    pub fn lies_down(self) -> &'static str {
        self.pick("down", "лежит")
    }
    /// The foes standing at a place.
    pub fn held_by(self, who: &str) -> String {
        if self.ru() {
            format!("там {who}")
        } else if who.contains(", ") {
            format!("{who} are there")
        } else {
            format!("{who} is there")
        }
    }
    /// The foes next to the human already, under the list: no walk to them is offered.
    pub fn beside_you(self, names: &str) -> String {
        if self.ru() {
            format!("Уже рядом с тобой: {names}.")
        } else {
            format!("Next to you already: {names}.")
        }
    }
    /// What the turn can't reach, under the list.
    pub fn too_far(self, names: &str) -> String {
        if self.ru() {
            format!("В этот ход не дойти: {names}.")
        } else {
            format!("Too far this turn: {names}.")
        }
    }
    /// The line that ends the turn.
    pub fn end_turn(self) -> &'static str {
        self.pick("End turn", "Закончить ход")
    }
    /// A side as the move pick names a creature's.
    pub fn side(self, side: Side) -> &'static str {
        match side {
            Side::Party => self.pick("party", "свой"),
            Side::Hostile => self.pick("hostile", "враг"),
            Side::Neutral => self.pick("neutral", "не враг"),
        }
    }
    /// A target to walk to first.
    pub fn walk(self) -> &'static str {
        self.pick(" (walk)", " (подойти)")
    }
    /// A target that lies unconscious.
    pub fn lies_unconscious(self) -> &'static str {
        self.pick(", unconscious", ", без сознания")
    }
    /// Why a spell stands in the list again as a Ritual: what it costs instead.
    pub fn ritual(self) -> &'static str {
        self.pick(
            "a ritual: ten more minutes to cast, spends nothing",
            "ритуал: колдовать на десять минут дольше, зато без затрат",
        )
    }
    /// The way out of a grapple the hero is better at, on its Escape line (CON-72).
    pub fn strong_side(self) -> &'static str {
        self.pick(" (you do this better)", " (тебе это лучше удаётся)")
    }
    /// A Frightened hero's refused step towards `source`, the one it fears (CON-72).
    pub fn too_afraid_to_near(self, source: &str) -> String {
        if self.ru() {
            format!("Страх не пускает ближе: там {source}.")
        } else {
            format!("Fear won't let you closer: {source} is there.")
        }
    }
    /// A Charmed hero's refused blow at `source`, the one who charmed it (CON-72).
    pub fn wont_strike_charmer(self, source: &str) -> String {
        if self.ru() {
            format!("Рука не поднимается на того, кто тебя очаровал: {source}.")
        } else {
            format!("Your hand won't rise against the one who charmed you: {source}.")
        }
    }
    /// Another target of the same move.
    pub fn another_target(self) -> &'static str {
        self.pick(", another target", ", другая цель")
    }
    /// An area aim and who it catches.
    pub fn aim_at(self, option: &str, at: &str, catches: &str) -> String {
        if self.ru() {
            format!("{option}: {at}, заденет: {catches}")
        } else {
            format!("{option} at {at}: catches {catches}")
        }
    }
    /// Where a hero goes to be as far from the other side as a leap takes them (API-101).
    pub fn away_from_foes(self) -> &'static str {
        self.pick("away from your enemies", "подальше от врагов")
    }
    /// A leap to a free space beside `who`.
    pub fn go_beside(self, option: &str, who: &str) -> String {
        if self.ru() {
            format!("{option} → встать рядом: {who}")
        } else {
            format!("{option} → next to {who}")
        }
    }
    /// The road to a place.
    pub fn take_road(self, to: &str, miles: i64) -> String {
        if self.ru() {
            format!("Дорога: {to} ({})", miles_ru(miles))
        } else {
            format!("Take the road to {to} ({miles} miles)")
        }
    }
    /// The road to a place at a fast pace.
    pub fn take_road_fast(self, to: &str, miles: i64) -> String {
        if self.ru() {
            format!(
                "Дорога: {to}, быстрым шагом, сегодня там ({})",
                miles_ru(miles)
            )
        } else {
            format!("Take the road to {to} at a fast pace, there today ({miles} miles)")
        }
    }
    /// An unexplored road.
    pub fn unexplored(self, miles: i64) -> String {
        if self.ru() {
            format!("Неизведанная дорога ({})", miles_ru(miles))
        } else {
            format!("Take an unexplored road ({miles} miles)")
        }
    }
    /// An unexplored road at a fast pace.
    pub fn unexplored_fast(self, miles: i64) -> String {
        if self.ru() {
            format!(
                "Неизведанная дорога быстрым шагом, сегодня до её конца ({})",
                miles_ru(miles)
            )
        } else {
            format!("Take an unexplored road at a fast pace, to its end today ({miles} miles)")
        }
    }
    /// On with the caravan.
    pub fn move_on(self) -> &'static str {
        self.pick("Move on with the caravan", "Идти дальше с обозом")
    }
    /// A fast pace to reach a place, or the road's end, today.
    pub fn push_on(self, to: Option<&str>) -> String {
        match (self.ru(), to) {
            (false, Some(to)) => format!("Push on at a fast pace to reach {to} today"),
            (false, None) => "Push on at a fast pace to reach the road's end today".into(),
            (true, Some(to)) => format!("Прибавить шагу, чтобы сегодня дойти: {to}"),
            (true, None) => "Прибавить шагу, чтобы сегодня дойти до конца дороги".into(),
        }
    }
    /// Camp for the night.
    pub fn make_camp(self) -> &'static str {
        self.pick("Make camp for the night", "Встать лагерем на ночь")
    }
    /// Rooms at the inn.
    pub fn take_rooms(self) -> &'static str {
        self.pick(
            "Take rooms at the inn for the night",
            "Снять комнаты на постоялом дворе",
        )
    }
    /// The scout's walk.
    pub fn scout(self) -> &'static str {
        self.pick("Walk ahead as the scout", "Идти впереди разведчиком")
    }
    /// The level-up list's first line, which Enter takes.
    pub fn recommended(self, names: &str) -> String {
        if self.ru() {
            format!("Взять предложенное: {names} (Enter)")
        } else {
            format!("Take the recommended: {names} (Enter)")
        }
    }

    /// A scene this run passes over: its title.
    pub fn passed_over_title(self) -> &'static str {
        self.pick("Passed over", "Сцена пропущена")
    }
    /// A scene this run passes over, and where the party goes.
    pub fn passed_over(self, scene: &str, next: &str) -> String {
        if self.ru() {
            "Эту сцену прогон не играет: отряд идёт дальше.".into()
        } else {
            format!("This run doesn't play {scene}: the party goes on to {next}.")
        }
    }
    /// The road's end: its title.
    pub fn journey_end(self) -> &'static str {
        self.pick("Journey's end", "Конец пути")
    }
    /// The last turn at a contract's end.
    pub fn last_turn(self, place: &str) -> String {
        if self.ru() {
            format!(
                "Подряд выполнен. У тебя ещё один ход здесь ({place}), и на этом история пока остановится."
            )
        } else {
            format!(
                "The contract is done. You have one last turn in {place} before the story rests."
            )
        }
    }
    /// A contract done.
    pub fn contract_done(self, place: &str) -> String {
        if self.ru() {
            format!("Подряд на охрану обоза выполнен: обоз дошёл ({place}).")
        } else {
            format!("The escort contract to {place} is done.")
        }
    }
    /// What the journey earned.
    pub fn earned(self, wages: Option<&str>, xp: Option<i64>) -> String {
        // JS drops an empty string and a 0 alike.
        let wages = wages.filter(|w| !w.is_empty());
        let xp = xp.filter(|x| *x != 0);
        let mut parts = Vec::new();
        if self.ru() {
            parts.extend(wages.map(|w| format!("{w} жалованья")));
            parts.extend(xp.map(|x| format!("{x} опыта")));
            format!("За этот путь заработано: {}.", parts.join(" и "))
        } else {
            parts.extend(wages.map(|w| format!("{w} in wages")));
            parts.extend(xp.map(|x| format!("{x} experience")));
            format!("On this journey you earned {}.", parts.join(" and "))
        }
    }
    /// Enough experience for the next level.
    pub fn enough_xp(self) -> &'static str {
        self.pick(
            "You have enough experience for your next level.",
            "Опыта хватает на следующий уровень.",
        )
    }
    /// How much experience the next level needs.
    pub fn more_xp(self, points: i64) -> String {
        if self.ru() {
            format!("До следующего уровня ещё {points} опыта.")
        } else {
            format!("{points} more experience brings your next level.")
        }
    }
    /// The party is kept.
    pub fn party_kept(self) -> &'static str {
        self.pick(
            "Your party is kept for the next journey.",
            "Отряд сохранён для следующего пути.",
        )
    }
    /// The road's title.
    pub fn on_the_road(self) -> &'static str {
        self.pick("On the road", "В пути")
    }
    /// The human drives the caravan.
    pub fn your_caravan(self) -> &'static str {
        self.pick(
            "The caravan is yours: you make the call, with the Blades' advice.",
            "Обоз твой: решаешь ты, наёмники советуют.",
        )
    }
    /// The merchant drives the caravan.
    pub fn merchant_decides(self) -> &'static str {
        self.pick(
            "The merchant decides; your word is advice.",
            "Решает хозяин обоза, а твоё слово будет советом.",
        )
    }
    /// The Blades decide.
    pub fn blades_decide(self) -> &'static str {
        self.pick("The Blades decide together.", "Наёмники решают вместе.")
    }
    /// A number not on the list: its title.
    pub fn no_such_number(self) -> &'static str {
        self.pick("No such number", "Такого номера нет")
    }
    /// Words said at the table: their title.
    pub fn said_at_table(self) -> &'static str {
        self.pick("Said at the table", "Сказано за столом")
    }
    /// The level-up list's title.
    pub fn level_up(self) -> &'static str {
        self.pick("Level up", "Новый уровень")
    }
    /// The level-up list's hint.
    pub fn level_up_hint(self) -> &'static str {
        self.pick(
            "Pick a number, or press Enter for the recommended choice.",
            "Выбери номер или нажми Enter, чтобы взять предложенное.",
        )
    }
    /// A level-up group's title.
    pub fn level_title(self, level: i64, label: &str, more: Option<i64>) -> String {
        if self.ru() {
            let more = more.map_or_else(String::new, |m| format!(" (выбрать ещё {m})"));
            format!("Уровень {level}: {label}{more}")
        } else {
            let more = more.map_or_else(String::new, |m| format!(" (pick {m} more)"));
            format!("Level {level}: {label}{more}")
        }
    }
    /// The line that opens a level-up.
    pub fn level_up_line(self, level: i64) -> String {
        if self.ru() {
            format!("Перейти на уровень {level}")
        } else {
            format!("Level up to level {level}")
        }
    }
    /// The line that opens the morning's change of ready spells (API-111).
    pub fn prepare_spells_line(self) -> &'static str {
        self.pick(
            "Change the spells you have ready",
            "Сменить заклинания, которые держишь наготове",
        )
    }
    /// The title of the list of ready spells to change.
    pub fn ready_spells(self) -> &'static str {
        self.pick("Your spells this morning", "Твои заклинания этим утром")
    }
    /// The title of one step of that change.
    pub fn morning_title(self, label: &str) -> String {
        format!("{}: {label}", self.ready_spells())
    }
    /// A pick from 1 to `count`.
    pub fn pick_range(self, count: i64) -> String {
        if self.ru() {
            format!("Выбери номер от 1 до {count}.")
        } else {
            format!("Pick 1 to {count}.")
        }
    }
    /// The human's turn.
    pub fn your_turn(self) -> &'static str {
        self.pick(
            "Your turn: pick a number from the list, or say what you do.",
            "Твой ход: выбери номер из списка или скажи, что делаешь.",
        )
    }
    /// No reaction is open: its title.
    pub fn nothing_to_react(self) -> &'static str {
        self.pick("Nothing to react to", "Нечего выбирать")
    }
    /// A pick or words.
    pub fn pick_or_say(self) -> &'static str {
        self.pick(
            "Pick a number from the list, or say what you do.",
            "Выбери номер из списка или скажи, что делаешь.",
        )
    }
    /// Words or the options.
    pub fn say_or_options(self) -> &'static str {
        self.pick(
            "Say what you do, or type /options.",
            "Скажи, что делаешь, или набери /options.",
        )
    }
    /// A number not on the list.
    pub fn no_such_on_list(self, number: i64) -> String {
        if self.ru() {
            format!("В списке нет номера {number}. Набери /options, чтобы увидеть его снова.")
        } else {
            format!("There is no {number} on the list. Type /options to see it again.")
        }
    }
    /// A walk that stopped short: its title.
    pub fn stopped_short(self) -> &'static str {
        self.pick("Stopped short", "Не дойти")
    }
    /// A walk that stopped short: how far it went, who it provoked, and whether someone stood
    /// where it was going (`taken`) rather than the movement running out.
    pub fn moved_short(self, feet: i64, provoked: &str, taken: bool) -> String {
        if self.ru() {
            let why = if taken {
                ", дальше не пройти: на том месте уже кто-то стоит"
            } else {
                ", и шаги на этот ход кончились: до цели ещё не дойти"
            };
            let provoked = if provoked.is_empty() {
                String::new()
            } else {
                format!(". Вслед тебе может ударить: {provoked}")
            };
            format!("Пройдено {}{why}{provoked}.", feet_ru(feet))
        } else {
            let why = if taken {
                "stopped short: someone already stands there"
            } else {
                "stopped short, as far as movement goes: not there yet"
            };
            let provoked = if provoked.is_empty() {
                String::new()
            } else {
                format!("; provoked {provoked}")
            };
            format!("You moved {feet} ft; {why}{provoked}.")
        }
    }
    /// A pick the table refused: its title.
    pub fn not_accepted(self) -> &'static str {
        self.pick("Not accepted", "Не принято")
    }
    /// A refusal with no engine reason.
    pub fn not_now(self) -> &'static str {
        self.pick(
            "Not now: the table is waiting on something else.",
            "Сейчас нельзя: стол ждёт другого.",
        )
    }
    /// A second quick deed before a fight (design `what-never-worked-design.md`, L11).
    pub fn one_quick_deed(self) -> &'static str {
        self.pick(
            "There is time for one quick thing before the fight, and yours is spent. The rest can wait for your turn.",
            "До боя есть время на что-то одно, и оно уже потрачено. Остальное сделаешь в свой ход.",
        )
    }
    /// A blow picked before a fight has begun (L12).
    pub fn strike_waits(self) -> &'static str {
        self.pick(
            "That starts a fight. Say that you attack and it begins; you strike on your turn.",
            "С этого начинается бой. Скажи, что нападаешь, и он начнётся, а ударишь в свой ход.",
        )
    }
    /// The hero's turn begins on fire: the title.
    pub fn you_burn(self) -> &'static str {
        self.pick("You are on fire!", "Ты горишь!")
    }
    /// What the hero can do about it, `douse` when someone at hand has water or a blanket (L6).
    pub fn how_to_put_out(self, douse: bool) -> String {
        let fall = self.pick(
            "Drop and roll: the flames go out for sure, but you will have to get up again.",
            "Падай и катись: пламя погаснет наверняка, но потом придётся вставать.",
        );
        let water = self.pick(
            " Or put it out with the water or the blanket you have at hand, and stay on your feet.",
            " Или потуши огонь водой или одеялом, они под рукой, и устоишь на ногах.",
        );
        let fight = self.pick(" Or fight on and burn.", " Или дерись дальше и гори.");
        format!("{fall}{}{fight}", if douse { water } else { "" })
    }
    /// Words not understood: the title.
    pub fn not_understood(self) -> &'static str {
        self.pick("Not understood", "Не понято")
    }
    /// Words not understood.
    pub fn not_understood_text(self) -> &'static str {
        self.pick(
            "I didn't get that; pick from /options.",
            "Не понятно; выбери из /options.",
        )
    }
    /// A reaction not on the list: the title.
    pub fn no_such_reaction(self) -> &'static str {
        self.pick("No such reaction", "Такого ответа нет")
    }
    /// A reaction to the hero's own hit or check: Divine Smite, Tactical Mind.
    pub fn add_to_own(self) -> &'static str {
        self.pick(
            "You can put more behind that.",
            "В это можно вложить больше.",
        )
    }
    /// A reaction not on the list.
    pub fn no_such_reaction_text(self, number: i64, count: i64) -> String {
        if self.ru() {
            format!(
                "Ответа {number} нет. Скажи «да» или «нет» или выбери {}.",
                numbers(count, " или ", "от 1 до ")
            )
        } else {
            format!(
                "There is no reaction {number}. Answer y or n, or {}.",
                numbers(count, " or ", "1 to ")
            )
        }
    }
    /// The surrender pick's title.
    pub fn surrender(self) -> &'static str {
        self.pick("Surrender", "Сдача")
    }
    /// Spare those who surrender.
    pub fn accept_surrender(self, names: &str) -> String {
        if self.ru() {
            format!("Пощадить: {names}")
        } else {
            format!("Spare {names}")
        }
    }
    /// Spare the one who gives up while others fight on (AGT-222).
    pub fn spare_and_fight(self) -> &'static str {
        self.pick(
            "Spare them, and fight the rest",
            "Пощадить, а с остальными биться дальше",
        )
    }
    /// Refuse the surrender of one of several.
    pub fn no_quarter(self) -> &'static str {
        self.pick("Give no quarter", "Не щадить")
    }
    /// The title of the pick on a deal with the foes (AGT-222).
    pub fn terms(self) -> &'static str {
        self.pick("A deal", "Уговор")
    }
    /// Agree to what the foes offer.
    pub fn accept_terms(self) -> &'static str {
        self.pick("Agree, and the fight stops", "Согласиться и прекратить бой")
    }
    /// Fight on.
    pub fn fight_on(self) -> &'static str {
        self.pick("Fight on", "Биться дальше")
    }
    /// The surrender pick's hint.
    pub fn surrender_hint(self) -> &'static str {
        self.pick(
            "Pick 1 or 2, or say what you do.",
            "Выбери 1 или 2 или скажи, что делаешь.",
        )
    }
    /// The night's title.
    pub fn the_night(self) -> &'static str {
        self.pick("The night", "Ночь")
    }
    /// The road's title.
    pub fn the_road(self) -> &'static str {
        self.pick("The road", "Дорога")
    }
    /// Not yet: its title.
    pub fn not_yet(self) -> &'static str {
        self.pick("Not yet", "Не сейчас")
    }
    /// A pick or Enter.
    pub fn pick_or_enter(self, count: i64) -> String {
        if self.ru() {
            format!("Выбери номер от 1 до {count} или нажми Enter для отмеченного.")
        } else {
            format!("Pick 1 to {count}, or press Enter for the marked one.")
        }
    }
    /// The sheet's title.
    pub fn sheet(self) -> &'static str {
        self.pick("Sheet", "Лист персонажа")
    }
    /// The places' title.
    pub fn where_(self) -> &'static str {
        self.pick("Where", "Где ты")
    }
    /// The map's title.
    pub fn map(self) -> &'static str {
        self.pick("Map", "Карта")
    }
    /// No map here.
    pub fn no_map(self) -> &'static str {
        self.pick(
            "There is no map here: this adventure is not on the road.",
            "Здесь нет карты: это приключение не в дороге.",
        )
    }
    /// The options' title.
    pub fn options(self) -> &'static str {
        self.pick("Options", "Что можно сделать")
    }
    /// Not the human's turn.
    pub fn not_your_turn(self) -> &'static str {
        self.pick("It isn't your turn.", "Сейчас не твой ход.")
    }
    /// The options' hint.
    pub fn options_hint(self) -> &'static str {
        self.pick(
            "Pick a number, or say what you do: the DM offers the rest.",
            "Выбери номер или скажи, что делаешь: остальное предложит рассказчик.",
        )
    }
    /// No options now.
    pub fn no_options(self) -> &'static str {
        self.pick("No options now.", "Сейчас выбирать нечего.")
    }
    /// The log's title.
    pub fn log(self) -> &'static str {
        self.pick("Log", "Последние события")
    }
    /// The usage's title.
    pub fn usage(self) -> &'static str {
        self.pick("Usage", "Расход")
    }
    /// Suggestions on.
    pub fn suggest_on(self) -> &'static str {
        self.pick(
            "Suggestions on: three moves out of a fight.",
            "Подсказки включены: три хода вне боя.",
        )
    }
    /// Suggestions off.
    pub fn suggest_off(self) -> &'static str {
        self.pick(
            "Suggestions off. /suggest turns them on again.",
            "Подсказки выключены. /suggest включает их снова.",
        )
    }
    /// The table went down in the middle of a beat (saves design §8).
    pub fn lost_beat(self) -> &'static str {
        self.pick(
            "The connection failed and the last moment was lost. Everything before it is kept.",
            "Связь прервалась, и последний момент потерялся. Всё, что было до него, сохранилось.",
        )
    }

    /// The heading over [`Seat::starts_again`].
    pub fn starts_again_title(self) -> &'static str {
        self.pick("This scene starts again", "Сцена начинается заново")
    }

    /// A story whose rules have changed opens at its scene's start (saves design §8).
    pub fn starts_again(self) -> &'static str {
        self.pick(
            "We have changed the game since you last played, so you play this scene from its beginning. Everything said, found and fought in it is undone, and everything before it is kept. You and your companions start it rested and unhurt.",
            "Мы изменили игру, поэтому эту сцену придётся сыграть с самого начала. Разговоры, находки и бои в ней отменяются, а то, что было раньше, сохранилось. Ты и твои спутники начинаете её отдохнувшими и невредимыми.",
        )
    }

    /// A saved party whose dead include the human's own character, `name`, is not played
    /// (API-122): the others are the game's to play, and the party stays as it was saved.
    pub fn your_character_is_dead(self, name: &str) -> String {
        if self.ru() {
            format!(
                "{name}: этого персонажа больше нет в живых. В этом отряде он был твоим; за остальных играет игра. Отряд остаётся сохранённым как есть. Чтобы играть, начни новый отряд."
            )
        } else {
            format!(
                "{name} is dead, and {name} was your character in this party; the game plays the others. The party stays saved as it is. To play, start a new party."
            )
        }
    }

    /// A made hero written down dead is offered no table (CON-155, prologue party design H2).
    pub fn hero_is_dead(self, name: &str) -> String {
        if self.ru() {
            format!(
                "{name}: этого героя больше нет в живых, и его история окончена. Чтобы играть снова, создай нового героя."
            )
        } else {
            format!(
                "{name} is dead, and a dead hero's story is over. To play again, make a new hero."
            )
        }
    }

    /// The adventure that starts a hero's party, `title`, is gone through once by each hero
    /// (CON-155); `next` is the one that comes after it, when the pack names one.
    pub fn played_once(self, name: &str, title: &str, next: Option<&str>) -> String {
        if self.ru() {
            let on = match next {
                Some(next) => format!("Герой и отряд идут дальше: «{next}»."),
                None => "Герой и отряд идут дальше, в приключение, которое следует за этим.".into(),
            };
            format!(
                "{name}: «{title}» этот герой уже прошёл, а каждый герой проходит это приключение один раз. {on}"
            )
        } else {
            let on = next.unwrap_or("the adventure that follows it");
            format!(
                "{name} has already been through {title}, and each hero goes through it once. {name} and the company go on in {on}."
            )
        }
    }

    /// The party is not saved, so the adventure that follows, `title`, does not open (CON-155,
    /// prologue party design §6): its file could not be written, or that adventure did not take
    /// the party and the file is left as it was. What the book made of the hero is kept
    /// whatever happens to the party's file.
    pub fn next_not_saved(self, title: &str) -> String {
        if self.ru() {
            format!(
                "Следующая история, «{title}», сейчас не откроется: игра не смогла сохранить то, что эта история дала твоему герою и спутникам. Сам герой, созданный тобой, цел."
            )
        } else {
            format!(
                "The next story, {title}, can't open now: the game failed to save what this story gave your hero and companions. The hero you made is kept."
            )
        }
    }

    /// The party is saved and taken, and the adventure that follows, `title`, does not start
    /// (CON-155).
    pub fn next_not_opened(self, title: &str) -> String {
        if self.ru() {
            format!(
                "Следующая история, «{title}», не открылась. Ничего не пропало: твой герой и спутники сохранены такими, какими вышли из этой."
            )
        } else {
            format!(
                "The next story, {title}, did not open. Nothing is lost: your hero and companions are saved as they came out of this one."
            )
        }
    }

    /// A story this build can't open, saved by version `then` (saves design §8).
    pub fn cannot_go_on(self, title: &str, then: &str, now: &str) -> String {
        if self.ru() {
            format!(
                "Твою историю «{title}» больше не открыть. Мы изменили игру: сейчас это версия {now}, и истории из версии {then} она не читает. Это сделали мы, а не ты. Если захочешь, эту историю можно начать заново."
            )
        } else {
            format!(
                "Your story in {title} can't be opened any more. We have changed the game: this is version {now}, and it can't read a story from version {then}. This is our doing, not yours. If you like, you can begin {title} anew."
            )
        }
    }

    /// The run's end, from why it ended and how it stopped.
    pub fn ended(self, reason: &str, stop: Option<StopKind>) -> String {
        if stop == Some(StopKind::UsageLimit) {
            return self.limit_reached(reason, &jiff::ZonedDateTime::now());
        }
        if self.ru() {
            return ended_ru(reason, stop);
        }
        // A run cut to a few scenes names the next scene's id: the seat gets plain words instead.
        if reason.contains("stops before") {
            "this is where the game ends; everything you played is saved".into()
        } else {
            reason.into()
        }
    }

    /// The plan's limit stopped the game (nat20-app `docs/picture-book-design.md` §11): what
    /// happened, and when ChatGPT gave the time (AGT-169), when the player can play again by this
    /// computer's clock, with the day when that is not today.
    fn limit_reached(self, reason: &str, now: &jiff::ZonedDateTime) -> String {
        let again = reset_at(reason)
            .and_then(|at| at.parse::<jiff::Timestamp>().ok())
            .map(|at| at.to_zoned_datetime(now.time_zone().clone()));
        let Some(again) = again else {
            return self
                .pick(
                    "The game has stopped: your ChatGPT subscription has reached its limit, and there is no word on when you can play again.",
                    "Игра остановилась: твоя подписка ChatGPT дошла до лимита, а когда снова можно будет играть, не сказано.",
                )
                .into();
        };
        let time = again.strftime("%-H:%M");
        let day = again.day();
        let when = match (self.ru(), again.date() == now.date()) {
            (true, true) => format!("в {time}"),
            (true, false) => format!("{day} {} в {time}", month_ru(again.month())),
            (false, true) => format!("at {time}"),
            (false, false) => format!("on {day} {} at {time}", again.strftime("%B")),
        };
        if self.ru() {
            format!(
                "Игра остановилась: твоя подписка ChatGPT дошла до лимита. Снова играть можно будет {when}."
            )
        } else {
            format!(
                "The game has stopped: your ChatGPT subscription has reached its limit. You can play again {when}."
            )
        }
    }
}

/// A month after a day's number, in Russian: «28 декабря».
fn month_ru(month: i8) -> &'static str {
    match month {
        1 => "января",
        2 => "февраля",
        3 => "марта",
        4 => "апреля",
        5 => "мая",
        6 => "июня",
        7 => "июля",
        8 => "августа",
        9 => "сентября",
        10 => "октября",
        11 => "ноября",
        _ => "декабря",
    }
}

// DEPRECATED(CON-87): drop down to `condition_ru`: Russian-only words (F08 dropped by Stas,
// 2026-12-11).
fn feet_ru(ft: i64) -> String {
    plural(ft, "фут", "фута", "футов")
}

fn miles_ru(miles: i64) -> String {
    plural(miles, "миля", "мили", "миль")
}

/// Why the run ended, in Russian: the table's own reasons, by how the run stopped. The plan's limit
/// has its own words ([`Seat::limit_reached`]).
fn ended_ru(reason: &str, stop: Option<StopKind>) -> String {
    match stop {
        Some(StopKind::TimeLimit) => "вышло время игры".into(),
        Some(StopKind::Stalled) => "история перестала двигаться".into(),
        Some(StopKind::Login) => "нужно снова войти в учётную запись".into(),
        Some(StopKind::Offline) => "пропала связь".into(),
        Some(StopKind::Operator) => "игру закончили на компьютере".into(),
        Some(StopKind::Crash) => "сбой программы; всё сыгранное сохранено".into(),
        None if reason.contains("escort contract is done") => "подряд выполнен, обоз дошёл".into(),
        None if reason.contains("adventure is over") => "история подошла к концу".into(),
        None if reason.contains("day limit") => "последний день игры прошёл".into(),
        None if reason.contains("stops before") => {
            "на этом игра кончается; всё сыгранное сохранено".into()
        }
        Some(StopKind::UsageLimit) | None => "игра окончена".into(),
    }
}

/// `resets at <ISO time>` in a limit's reason: TS's `/resets at (\d{4}-\d\d-\d\dT[\d:.]+Z)/`.
/// The time in it is always `toISOString`'s (`game/src/errors.ts`), which jiff and JS read alike.
fn reset_at(reason: &str) -> Option<&str> {
    reason.match_indices("resets at ").find_map(|(i, head)| {
        let rest = &reason[i + head.len()..];
        let bytes = rest.as_bytes();
        let digits = |range: std::ops::Range<usize>| {
            bytes
                .get(range)
                .is_some_and(|b| b.iter().all(u8::is_ascii_digit))
        };
        let shaped = digits(0..4)
            && bytes.get(4) == Some(&b'-')
            && digits(5..7)
            && bytes.get(7) == Some(&b'-')
            && digits(8..10)
            && bytes.get(10) == Some(&b'T');
        if !shaped {
            return None;
        }
        let time = bytes[11..]
            .iter()
            .take_while(|b| b.is_ascii_digit() || **b == b':' || **b == b'.')
            .count();
        (time > 0 && bytes.get(11 + time) == Some(&b'Z')).then(|| &rest[..12 + time])
    })
}

/// Each skill in Russian, as the seat says it (TS `SKILLS_RU`).
pub fn skill_ru(skill: Skill) -> &'static str {
    match skill {
        Skill::Acrobatics => "Акробатика",
        Skill::AnimalHandling => "Уход за животными",
        Skill::Arcana => "Магия",
        Skill::Athletics => "Атлетика",
        Skill::Deception => "Обман",
        Skill::History => "История",
        Skill::Insight => "Проницательность",
        Skill::Intimidation => "Запугивание",
        Skill::Investigation => "Анализ",
        Skill::Medicine => "Медицина",
        Skill::Nature => "Природа",
        Skill::Perception => "Внимательность",
        Skill::Performance => "Выступление",
        Skill::Persuasion => "Убеждение",
        Skill::Religion => "Религия",
        Skill::SleightOfHand => "Ловкость рук",
        Skill::Stealth => "Скрытность",
        Skill::Survival => "Выживание",
    }
}

/// Each condition's name for the panel and the sheet in Russian (TS `CONDITION_NAMES_RU`).
pub fn condition_ru(condition: Condition) -> &'static str {
    match condition {
        Condition::Blinded => "ничего не видит",
        Condition::Charmed => "под чарами",
        Condition::Deafened => "ничего не слышит",
        Condition::Frightened => "страх",
        Condition::Grappled => "в захвате",
        Condition::Incapacitated => "не может действовать",
        Condition::Invisible => "невидимость",
        Condition::Paralyzed => "паралич",
        Condition::Petrified => "камень",
        Condition::Poisoned => "яд",
        Condition::Prone => "на земле",
        Condition::Restrained => "не может сдвинуться",
        Condition::Stunned => "оглушение",
        Condition::Unconscious => "без сознания",
    }
}

/// Why the engine refused a pick, as a seat says it (TS `refusedLine`).
pub fn refused_line(language: Language, reason: RejectReason) -> &'static str {
    let (en, ru) = refused(reason);
    match language {
        Language::En => en,
        Language::Ru => ru,
    }
}

/// A refusal at a Russian seat: the reason's line, else the code's (TS `refusedRu`).
pub fn refused_ru(code: Option<ErrorCode>, reason: Option<RejectReason>) -> &'static str {
    match (reason, code) {
        (Some(reason), _) => refused(reason).1,
        (None, Some(code)) => error_ru(code),
        (None, None) => "Так нельзя.",
    }
}

/// The refusal of a blow that can't leave a foe alive, in the seat's language: the engine's own
/// message does not say what to do about it.
pub fn cannot_spare(language: Language, reason: RejectReason) -> Option<&'static str> {
    if reason != RejectReason::CannotSpare {
        return None;
    }
    let (en, ru) = refused(reason);
    Some(match language {
        Language::En => en,
        Language::Ru => ru,
    })
}

/// The engine closes a move with `insufficient_resource` whether the turn's action is gone, the
/// move's own uses ran out or the walk is too long; a seat tells the three apart (TS
/// `CLOSED_WORDS`). Time takes `action_already_used`'s line.
pub fn used_up(language: Language) -> &'static str {
    match language {
        Language::En => "Used up; it comes back after a rest.",
        Language::Ru => "Израсходовано; вернётся после отдыха.",
    }
}

/// See [`used_up`].
pub fn too_far(language: Language) -> &'static str {
    match language {
        Language::En => "Too far to walk this turn.",
        Language::Ru => "Сюда за этот ход не дойти.",
    }
}

/// A reason's line in English and in Russian (TS `REFUSED_EN`, `REFUSED_RU`).
fn refused(reason: RejectReason) -> (&'static str, &'static str) {
    use RejectReason as R;
    match reason {
        R::OutOfRange => (
            "Too far: you can't reach from here.",
            "Слишком далеко: отсюда не достать.",
        ),
        R::NoValidTarget => ("There is no one to aim at now.", "Сейчас не по кому."),
        R::InvalidTarget => ("That target won't do.", "Эта цель не подходит."),
        R::InsufficientResource => (
            "Nothing is left for this now.",
            "На это не осталось сил или зарядов.",
        ),
        R::ActionAlreadyUsed => (
            "No time left for this on this turn.",
            "На это уже нет времени в этом ходу.",
        ),
        R::ConditionPrevents => (
            "Your condition won't let you do this now.",
            "Твоё состояние сейчас не даёт это сделать.",
        ),
        R::InBeastShape => (
            "Not in a beast's shape. Return to your own shape first.",
            "В зверином облике так не выйдет. Сначала верни свой облик.",
        ),
        R::ResistFirst => (
            "Your body isn't yours yet: try to break free first.",
            "Тело пока не твоё: сначала попробуй вырваться.",
        ),
        R::NotKnown => (
            "Your character can't do this.",
            "Твой персонаж этого не умеет.",
        ),
        R::NeedsTarget => ("Pick a target.", "Нужно выбрать цель."),
        R::NeedsPoint => ("Pick a place.", "Нужно выбрать место."),
        R::NeedsVariant => ("Pick how.", "Нужно выбрать, как именно."),
        R::NoPath => ("There is no way through to there.", "Туда не пройти."),
        R::EndingTaken => (
            "That part of the story is already over.",
            "Эта часть истории уже позади.",
        ),
        R::AlreadyAttempted => (
            "That was tried already; a second go won't do better.",
            "Это уже пробовали; второй раз так же не выйдет.",
        ),
        R::ConditionNotMet => (
            "There is no call for this now.",
            "Сейчас для этого нет повода.",
        ),
        R::Automatic => ("That will happen by itself.", "Это и так выйдет само."),
        R::AlreadySpawned => ("That has happened already.", "Это уже случилось."),
        R::NotProficient => (
            "Your character isn't trained in this.",
            "Твой персонаж в этом не обучен.",
        ),
        R::NoItemLeft => ("There is none of it left.", "Этого больше не осталось."),
        R::AreaEmpty => ("There is nobody there.", "Там никого нет."),
        R::NoFreeSpace => (
            "You see no free space there. Nothing is spent: pick another place.",
            "Свободного места там не видно. Ничего не потрачено: выбери другое.",
        ),
        R::NotCarried
        | R::InsufficientFunds
        | R::CannotEquip
        | R::AttunementFull
        | R::CannotAttune
        | R::NothingCarried
        | R::NoRoom => refused_over_things(reason),
        R::NotFallen => (
            "They haven't fallen: not like that.",
            "Он не упал: так нельзя.",
        ),
        R::CannotSpare => (
            "You mean to leave your foe alive, and only a blow up close can be held back: this may kill. It is still your turn. Strike up close, or choose the same again to do it anyway.",
            "Не насмерть можно ударить только вблизи, а это может убить. Ход ещё твой: ударь вблизи или выбери то же самое ещё раз, если всё равно.",
        ),
        R::PersonDead
        | R::PersonKept
        | R::NotDriver
        | R::NoRoad
        | R::PaceTooFast
        | R::DayOver
        | R::Overloaded
        | R::NoInn
        | R::CardPending
        | R::NoCard
        | R::CardNotOffered
        | R::NoSay
        | R::AlreadySpoke
        | R::WaitingForAdvice
        | R::UnknownChoice
        | R::NotEnoughXp
        | R::LevelUpOpen
        | R::NoLevelUp
        | R::NotAfterARest
        | R::NightFalls
        | R::BadPicks
        | R::OwnMoveTaken
        | R::BadOwnMove => refused_on_road(reason),
    }
}

/// The lines of the reasons about things: what is carried, worn, paid for and attuned to.
fn refused_over_things(reason: RejectReason) -> (&'static str, &'static str) {
    use RejectReason as R;
    match reason {
        R::NotCarried => ("You don't have it with you.", "У тебя этого нет с собой."),
        R::InsufficientFunds => ("Not enough money.", "Не хватает денег."),
        R::CannotEquip => (
            "You can't wear that, or wield it.",
            "Это не наденешь и в бой не возьмёшь.",
        ),
        R::AttunementFull => (
            "Three things serve you already, and there can be no more. Let one go at a rest first.",
            "Тебе уже служат три вещи, больше нельзя. Сначала отпусти одну на привале.",
        ),
        R::CannotAttune => (
            "This thing has no more to give you. Use it as it is.",
            "Больше эта вещь тебе ничего не откроет. Пользуйся ею как есть.",
        ),
        R::NothingCarried => ("They carry nothing.", "У него ничего нет."),
        R::NoRoom => ("There isn't room.", "Места не хватит."),
        _ => refused_on_road(reason),
    }
}

/// The lines of the road's reasons: the caravan, its cards and the new level.
fn refused_on_road(reason: RejectReason) -> (&'static str, &'static str) {
    use RejectReason as R;
    match reason {
        R::PersonDead => (
            "That person is no longer alive.",
            "Этого человека уже нет в живых.",
        ),
        R::PersonKept => (
            "That person can't come here now.",
            "Этот человек сейчас не может сюда прийти.",
        ),
        R::NotDriver => ("You don't drive the caravan.", "Обоз ведёшь не ты."),
        R::NoRoad => ("No road leads there from here.", "Отсюда туда нет дороги."),
        R::PaceTooFast => (
            "This road can't be taken that fast.",
            "Так быстро по этой дороге не пройти.",
        ),
        R::DayOver => (
            "The road is done for today: time to make camp.",
            "На сегодня дорога кончена: пора на ночлег.",
        ),
        R::Overloaded => ("The caravan can't carry that.", "Обоз этого не увезёт."),
        R::NoInn => ("There is no inn here.", "Здесь нет постоялого двора."),
        R::CardPending => (
            "First decide what to do on the road.",
            "Сначала нужно решить, что делать на дороге.",
        ),
        R::NoCard => (
            "There is nothing to decide on the road now.",
            "Сейчас решать на дороге нечего.",
        ),
        R::CardNotOffered => ("That isn't offered now.", "Этого сейчас не предлагают."),
        R::NoSay => ("It isn't your word here.", "Здесь не твоё слово."),
        R::AlreadySpoke => ("You have had your say.", "Твоё слово уже сказано."),
        R::WaitingForAdvice => (
            "The Hired Blades speak first.",
            "Сначала слово за наёмниками.",
        ),
        R::UnknownChoice => ("There is no such choice.", "Такого выбора нет."),
        R::NotEnoughXp => (
            "Not enough experience for a new level yet.",
            "Опыта на новый уровень пока мало.",
        ),
        R::LevelUpOpen => (
            "Finish the new level first.",
            "Сначала закончи выбор нового уровня.",
        ),
        R::NoLevelUp => ("There is no new level now.", "Сейчас нового уровня нет."),
        R::NotAfterARest => (
            "You can change your spells in the morning, after a night's sleep.",
            "Сменить заклинания можно утром, после ночного сна.",
        ),
        R::NightFalls => (
            "It is getting dark: time to make camp.",
            "Темнеет: пора вставать на ночлег.",
        ),
        R::BadPicks => ("Pick as many as asked.", "Выбери столько, сколько просят."),
        R::OwnMoveTaken => ("Your own move is offered already.", "Своё уже предложили."),
        R::BadOwnMove => (
            "Your own move can't be offered like that.",
            "Так своё не предложить.",
        ),
        _ => ("That can't be done now.", "Так нельзя."),
    }
}

// DEPRECATED(CON-87): drop: Russian-only words (F08 dropped by Stas, 2026-12-11).
/// An engine error's line at a Russian seat (TS `ERROR_RU`).
fn error_ru(code: ErrorCode) -> &'static str {
    use ErrorCode as E;
    match code {
        E::BadRequest => "Стол не понял этот ход.",
        E::UnsupportedVersion => "Стол и движок разных версий.",
        E::NoSession => "Игра ещё не началась.",
        E::NoScene => "Сцена ещё не началась.",
        E::UnknownCreature => "Такого здесь нет.",
        E::UnknownOption => "Такого хода нет.",
        E::UnknownCheck => "Такой проверки нет.",
        E::UnknownEnding => "У этой сцены нет такого конца.",
        E::UnknownAnchor => "Такого места здесь нет.",
        E::UnknownSpawn => "Такого здесь нет.",
        E::UnknownEncounter => "Такой встречи нет.",
        E::UnknownStatBlock => "Такого существа нет.",
        E::NoCampaign => "Это приключение не в дороге.",
        E::NotYourTurn => "Сейчас не твой ход.",
        E::StalePrompt => "Этот выбор уже прошёл.",
        E::NotVisible => "Ты этого не видишь.",
        E::WrongMode => "Сейчас так нельзя: не тот момент.",
        E::Rejected => "Так нельзя.",
        E::SurrenderNotAvailable => "Сдаваться сейчас некому.",
        E::NotImplemented => "Этого стол пока не умеет.",
        E::BadScene => "Со сценой что-то не так.",
        E::BadRoster => "С сохранённым отрядом что-то не так.",
        E::Internal => "Внутренняя ошибка стола.",
    }
}

/// The commands a seat can type, as the help names them (TS `UiWords["commandHelp"]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Command {
    /// `/options`.
    Options,
    /// `/sheet`.
    Sheet,
    /// `/where`.
    Where,
    /// `/map`.
    Map,
    /// `/who`.
    Who,
    /// `/log`.
    Log,
    /// `/usage`.
    Usage,
    /// `/suggest`.
    Suggest,
    /// `/panel`.
    Panel,
    /// `/mouse`.
    Mouse,
    /// `/help`.
    Help,
    /// `/quit`.
    Quit,
}

/// The seat's labels, prompt hints and panel (TS `UI_WORDS`, without the frozen page's own).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ui(pub Language);

impl Ui {
    fn pick(self, en: &'static str, ru: &'static str) -> &'static str {
        Seat(self.0).pick(en, ru)
    }

    fn ru(self) -> bool {
        self.0 == Language::Ru
    }

    /// The Narrator's label.
    pub fn dm(self) -> &'static str {
        self.pick("DM", "Рассказчик")
    }
    /// Speech to the human.
    pub fn to_you(self) -> &'static str {
        self.pick(" (to you)", " (тебе)")
    }
    /// Speech to someone: " to you", " to Torva".
    pub fn speech_to(self, name: Option<&str>) -> String {
        match (self.ru(), name) {
            (false, None) => " to you".into(),
            (false, Some(name)) => format!(" to {name}"),
            (true, None) => " (тебе)".into(),
            (true, Some(name)) => format!(" (для: {name})"),
        }
    }
    /// The Narrator's question's label.
    pub fn dm_asks(self) -> &'static str {
        self.pick("DM asks you", "Вопрос к тебе")
    }
    /// A reaction's label.
    pub fn reaction(self) -> &'static str {
        self.pick("Reaction", "Ответный ход")
    }
    /// A refused line's label.
    pub fn not_accepted(self) -> &'static str {
        self.pick("Not accepted", "Не принято")
    }
    /// The run's end.
    pub fn run_over(self) -> &'static str {
        self.pick("The run is over", "Игра окончена")
    }
    /// Minutes.
    pub fn minutes(self, count: i64) -> String {
        if self.ru() {
            format!("{count} мин")
        } else {
            format!("{count} min")
        }
    }
    /// What a command does.
    pub fn command_help(self, command: Command) -> &'static str {
        use Command as C;
        match command {
            C::Options => self.pick(
                "your numbered options now",
                "что можно сделать сейчас, по номерам",
            ),
            C::Sheet => self.pick("your character sheet", "лист твоего персонажа"),
            C::Where => self.pick(
                "places and the creatures you can see, with distances",
                "места и все, кого ты видишь, и до них сколько шагов",
            ),
            C::Map => self.pick(
                "the places you know, the roads, and where the caravan is",
                "знакомые места, дороги и где сейчас обоз",
            ),
            C::Who => self.pick(
                "who this is: /who Name; with no name, everyone. Also /кто",
                "кто это: /кто Имя; без имени: все, кого ты знаешь",
            ),
            C::Log => self.pick(
                "the last engine lines, with their roll ids",
                "последние события стола с номерами бросков",
            ),
            C::Usage => self.pick(
                "tokens and API-equivalent cost so far, per agent",
                "сколько уже потрачено на модели, по каждому за столом",
            ),
            C::Suggest => self.pick(
                "turn the three suggested moves out of a fight off or on",
                "выключить или включить три подсказки вне боя",
            ),
            C::Panel => self.pick(
                "fold the situation panel to one line, or open it again",
                "свернуть боковую панель в одну строку или раскрыть её",
            ),
            C::Mouse => self.pick(
                "select text by dragging instead of clicking names; /мышь too",
                "выделять текст вместо щелчков по именам; /мышь: то же",
            ),
            C::Help => self.pick("every command and key", "все команды и клавиши"),
            C::Quit => self.pick(
                "end the run (the run folder keeps everything so far)",
                "закончить игру (всё сыгранное сохранится в папке игры)",
            ),
        }
    }
    /// A command that doesn't exist, and the ones that do.
    pub fn no_command(self, name: &str, commands: &str) -> String {
        if self.ru() {
            format!("Команды /{name} нет. Есть такие: {commands}")
        } else {
            format!("There is no /{name}. Commands: {commands}")
        }
    }
    /// The table is busy.
    pub fn busy(self) -> &'static str {
        self.pick(
            "The table is busy: wait for your prompt. A command typed now is answered when it comes.",
            "Стол занят: дождись своей очереди. Команда, набранная сейчас, сработает, когда очередь придёт.",
        )
    }
    /// In a window whose seat another window took.
    pub fn elsewhere(self) -> &'static str {
        self.pick(
            "The game is open on another device or in another tab. Nothing is lost: reload this page to play here.",
            "Игра открыта на другом устройстве или в другой вкладке. Ничего не потеряно: чтобы играть здесь, обнови страницу.",
        )
    }
    /// A reaction takes y or n.
    pub fn answer_yes_no(self) -> &'static str {
        self.pick(
            "Answer y or n (да or нет), or the number of a reaction.",
            "Ответь «да» или «нет» или номером ответного хода.",
        )
    }
    /// The echo of y on a reaction.
    pub fn yes(self) -> &'static str {
        self.pick("yes", "да")
    }
    /// The echo of n on a reaction.
    pub fn no(self) -> &'static str {
        self.pick("no", "нет")
    }
    /// The help's title.
    pub fn help(self) -> &'static str {
        self.pick("Help", "Помощь")
    }
    /// The wait in the input row: who the table waits on, and where the commands are.
    pub fn wait(self, who: Option<&str>, seconds: Option<i64>) -> String {
        let (playing, ago, help) = if self.ru() {
            ("Стол играет", " с", "(/help — команды)")
        } else {
            ("The table is playing", "s", "(/help for commands)")
        };
        let who = who.unwrap_or(playing);
        match seconds {
            None if self.ru() => format!("ждём... {who} {help}"),
            None => format!("waiting... {who} {help}"),
            Some(s) if s >= 1 => format!("{who} · {s}{ago} {help}"),
            Some(_) => format!("{who} {help}"),
        }
    }
    /// The Narrator is thinking.
    pub fn dm_thinking(self) -> &'static str {
        self.pick("The Narrator is thinking", "Рассказчик думает")
    }
    /// A player is thinking.
    pub fn thinking(self, name: &str) -> String {
        if self.ru() {
            format!("{name} думает")
        } else {
            format!("{name} is thinking")
        }
    }
    /// The input row while the engine starts.
    pub fn engine_starting(self) -> &'static str {
        self.pick("The engine is starting", "Стол готовится")
    }
    /// The button that sends what was typed.
    pub fn send_line(self) -> &'static str {
        self.pick("Send", "Отправить")
    }
    /// The input row while the table waits for the phone that carries the model calls.
    pub fn waiting_for_phone(self) -> &'static str {
        self.pick(
            "Waiting for your phone: open Fine Print",
            "Стол ждёт телефон: открой «Мелкий шрифт»",
        )
    }
    /// The input row while that phone is signed out of ChatGPT.
    pub fn phone_signed_out(self) -> &'static str {
        self.pick(
            "Sign in with ChatGPT in Fine Print on your phone",
            "Войди в ChatGPT в «Мелком шрифте» на телефоне",
        )
    }
    /// The story's line when the table stops early, with why.
    pub fn stopping_for(self, why: &str) -> String {
        if self.ru() {
            format!("Игра останавливается: {why}.")
        } else {
            format!("Stopping: {why}.")
        }
    }
    /// Why: the run's time limit.
    pub fn time_limit(self, minutes: i64) -> String {
        if self.ru() {
            format!(
                "вышло отведённое время, {}",
                plural(minutes, "минута", "минуты", "минут")
            )
        } else {
            format!("the {minutes}-minute time limit")
        }
    }
    /// Why: stopped on the computer.
    pub fn stopped_at_host(self) -> &'static str {
        self.pick(
            "it was stopped on the computer",
            "её остановили на компьютере",
        )
    }
    /// The panel's lines.
    pub fn panel(self) -> Panel {
        Panel(self.0)
    }
}

// DEPRECATED(CON-87): drop: the situation panel's labels; the app writes them (N22 dropped by Stas,
// 2026-12-11).
/// The situation panel's words (TS `UiWords["panel"]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Panel(pub Language);

impl Panel {
    fn pick(self, en: &'static str, ru: &'static str) -> &'static str {
        Seat(self.0).pick(en, ru)
    }

    fn ru(self) -> bool {
        self.0 == Language::Ru
    }

    /// Out of a fight.
    pub fn explore(self) -> &'static str {
        self.pick("Explore", "Без боя")
    }
    /// Out of a fight with hostiles in sight.
    pub fn foes(self) -> &'static str {
        self.pick("Foes in sight", "Враги рядом")
    }
    /// Before the party's names.
    pub fn party(self) -> &'static str {
        self.pick(" · party: ", " · отряд: ")
    }
    /// A fight's round.
    pub fn round(self, n: i64) -> String {
        if self.ru() {
            format!("Раунд {n}")
        } else {
            format!("Round {n}")
        }
    }
    /// The human's turn.
    pub fn your_turn(self) -> &'static str {
        self.pick("your turn", "твой ход")
    }
    /// Someone's turn.
    pub fn turn_of(self, name: &str) -> String {
        if self.ru() {
            format!("ходит {name}")
        } else {
            format!("{name}'s turn")
        }
    }
    /// The human's turn in `n` turns.
    pub fn up_in(self, n: i64) -> String {
        if self.ru() {
            format!(" · твой ход через {n}")
        } else {
            format!(" · you are up in {n}")
        }
    }
    /// Who comes next.
    pub fn next(self, names: &str) -> String {
        if self.ru() {
            format!(" · дальше: {names}")
        } else {
            format!(" · next {names}")
        }
    }
    /// Old news.
    pub fn stale(self) -> &'static str {
        self.pick(" · stale", " · давние сведения")
    }
    /// More not shown.
    pub fn more(self, n: i64) -> String {
        if self.ru() {
            format!("ещё {n} · /where")
        } else {
            format!("+{n} more · /where")
        }
    }
    /// Who fell.
    pub fn fallen(self, names: &str) -> String {
        if self.ru() {
            format!("Выбыли: {names}")
        } else {
            format!("Fallen {names}")
        }
    }
    /// Hit points.
    pub fn hp(self, hp: i64, max: i64) -> String {
        if self.ru() {
            format!("здоровье {hp}/{max}")
        } else {
            format!("{hp}/{max} HP")
        }
    }
    /// Temporary hit points.
    pub fn temp(self, n: i64) -> String {
        if self.ru() {
            format!(" +{n} сверху")
        } else {
            format!(" +{n} temp")
        }
    }
    /// Concentration on a spell.
    pub fn concentrating(self, spell: &str) -> String {
        if self.ru() {
            format!("удерживает: {spell}")
        } else {
            format!("concentrating on {spell}")
        }
    }
    /// In reach.
    pub fn in_reach(self) -> &'static str {
        self.pick("in reach", "достать можно")
    }
    /// A distance, right-aligned in three places.
    pub fn feet(self, n: i64) -> String {
        if self.ru() {
            format!("{n:>3} фт")
        } else {
            format!("{n:>3} ft")
        }
    }
    /// A side's heading.
    pub fn sides(self, side: Side) -> &'static str {
        match side {
            Side::Hostile => self.pick("Foes", "Враги"),
            Side::Party => self.pick("Party", "Свои"),
            Side::Neutral => self.pick("Others", "Прочие"),
        }
    }
    /// A health band.
    pub fn health(self, band: HealthBand) -> &'static str {
        match band {
            HealthBand::Unhurt => self.pick("unhurt", "без ран"),
            HealthBand::Bloodied => self.pick("bloodied", "в ранах"),
            HealthBand::Down => self.pick("down", "вне боя"),
        }
    }
    /// A condition: its id in English.
    pub fn condition(self, condition: Condition) -> String {
        if self.ru() {
            condition_ru(condition).into()
        } else {
            wire_id(condition)
        }
    }
    /// A life state: its id in English.
    pub fn life(self, state: LifeState) -> String {
        if !self.ru() {
            return wire_id(state);
        }
        match state {
            LifeState::Conscious => "в сознании",
            LifeState::Unconscious => "без сознания",
            LifeState::Stable => "вне опасности",
            LifeState::KnockedOut => "без сознания, но дышит",
            LifeState::Dead => "погиб",
        }
        .into()
    }
    /// Spent.
    pub fn used(self) -> &'static str {
        self.pick("used", "потрачено")
    }
    /// Still there.
    pub fn free(self) -> &'static str {
        self.pick("free", "есть")
    }
    /// Uses left.
    pub fn left(self, n: i64) -> String {
        if self.ru() {
            format!("осталось {n}")
        } else {
            format!("{n} left")
        }
    }
    /// The Action.
    pub fn action(self) -> &'static str {
        self.pick("Action", "Действие")
    }
    /// The Bonus Action.
    pub fn bonus_action(self) -> &'static str {
        self.pick("Bonus Action", "Быстрое действие")
    }
    /// The Reaction.
    pub fn reaction_word(self) -> &'static str {
        self.pick("Reaction", "Ответ")
    }
    /// Movement left of the speed.
    pub fn movement_left(self, left: i64, speed: i64) -> String {
        if self.ru() {
            format!("шагов: {} из {speed}", feet_ru(left))
        } else {
            format!("{left} of {speed} ft left")
        }
    }
    /// A spell slot.
    pub fn slot(self, level: i64) -> String {
        if self.ru() {
            format!("ячейка круга {level}")
        } else {
            format!("level {level} slot")
        }
    }
    /// What an option takes from a pool of limited uses: a price, not what is left (Vera).
    pub fn spends(self, pool: &str, amount: u32) -> String {
        if self.ru() {
            format!("тратит: {pool}, {amount}")
        } else {
            format!("spends {amount} {pool}")
        }
    }
    /// A levelled spell cast without one.
    pub fn no_slot(self) -> &'static str {
        self.pick("free this time", "в этот раз даром")
    }
    /// The walk's card.
    pub fn move_card(self) -> &'static str {
        self.pick(
            "Walk next to a creature or to a place. Leaving a foe's reach lets it make an opportunity attack, unless you took Disengage.",
            "Подойти к кому-то или к месту. Уйдёшь от врага без осторожного отступления, и он может ударить вслед.",
        )
    }
    /// The end of the turn's card.
    pub fn end_turn_card(self) -> &'static str {
        self.pick(
            "End your turn. Whatever you didn't use is lost; your reaction comes back at the start of your next turn.",
            "Закончить ход. Неистраченное пропадает; ответный ход вернётся в начале твоего следующего хода.",
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn russian_counts_take_their_form() {
        let feet = |n| plural(n, "фут", "фута", "футов");
        assert_eq!(
            [1, 2, 5, 11, 12, 21, 22, 25, 111, 112].map(feet).join(", "),
            "1 фут, 2 фута, 5 футов, 11 футов, 12 футов, 21 фут, 22 фута, 25 футов, 111 футов, 112 футов"
        );
    }

    #[test]
    fn ids_are_titled_as_the_view_titles_them() {
        assert_eq!(titled("animal_handling"), "Animal Handling");
        assert_eq!(titled("potion_of_healing"), "Potion of Healing");
        assert_eq!(titled("of_mice"), "Of Mice");
        assert_eq!(titled("a.b__c"), "A B  C");
    }

    #[test]
    fn a_limits_reset_time_is_found_as_the_ts_pattern_finds_it() {
        assert_eq!(
            reset_at("limit; resets at 2026-12-11T09:30:00.000Z, try later"),
            Some("2026-12-11T09:30:00.000Z")
        );
        assert_eq!(
            reset_at("resets at soon; resets at 2026-12-11T09:30Z"),
            Some("2026-12-11T09:30Z")
        );
        assert_eq!(reset_at("resets at 2026-12-11T09:30:00"), None);
        assert_eq!(reset_at("resets at 2026-12-11TZ"), None);
    }

    /// The limit's line tells the time only when ChatGPT gave one it can read, and the day only
    /// when it is not today (nat20-app design §11, CON-119).
    #[test]
    fn a_limit_says_when_the_player_can_play_again() {
        let now: jiff::ZonedDateTime = "2026-12-25T19:00:00+02:00[+02:00]".parse().unwrap();
        let (en, ru) = (Seat(Language::En), Seat(Language::Ru));
        let reason =
            |at: &str| format!("The ChatGPT plan's usage limit was reached; it resets at {at}.");
        let today = reason("2026-12-25T19:40:00.000Z");
        assert_eq!(
            en.limit_reached(&today, &now),
            "The game has stopped: your ChatGPT subscription has reached its limit. You can play again at 21:40."
        );
        assert_eq!(
            ru.limit_reached(&today, &now),
            "Игра остановилась: твоя подписка ChatGPT дошла до лимита. Снова играть можно будет в 21:40."
        );
        let later = reason("2026-12-28T06:05:00.000Z");
        assert!(
            en.limit_reached(&later, &now)
                .ends_with("You can play again on 28 December at 8:05.")
        );
        assert!(
            ru.limit_reached(&later, &now)
                .ends_with("можно будет 28 декабря в 8:05.")
        );
        for unknown in [
            "The ChatGPT plan's usage limit was reached.".to_string(),
            reason("2026-13-45T19:40:00.000Z"),
        ] {
            assert_eq!(
                en.limit_reached(&unknown, &now),
                "The game has stopped: your ChatGPT subscription has reached its limit, and there is no word on when you can play again."
            );
            assert_eq!(
                ru.ended(&unknown, Some(StopKind::UsageLimit)),
                "Игра остановилась: твоя подписка ChatGPT дошла до лимита, а когда снова можно будет играть, не сказано."
            );
        }
    }
}
