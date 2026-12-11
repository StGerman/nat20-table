// DEPRECATED(CON-56): drop; the TS parity test it serves goes with the TS table, and byte-equal
// output with it (N02 dropped by Stas, 2026-12-11).
//! `cargo run -p xtask -- words < calls.json`: the seat's words as `nat20_table::words` writes
//! them, for `game/test/words-parity.test.ts` (CON-53). The input is a list of calls, each
//! `{"lang": "en"|"ru", "of": "seat"|"ui"|"panel"|"line", "name": <the TS key>, "args": [...]}`,
//! and the output the list of their lines. A value with no arguments is called with none.

use std::io::Read;

use nat20_seat_contract::Language;
use nat20_table::words::{self, Command, Panel, Seat, StopKind, Ui};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

#[derive(Deserialize)]
struct Call {
    lang: Language,
    of: String,
    name: String,
    #[serde(default)]
    args: Vec<Value>,
}

/// One call's arguments, read as the TS function takes them.
struct Args<'a>(&'a [Value]);

impl Args<'_> {
    fn value(&self, i: usize) -> &Value {
        self.0.get(i).unwrap_or(&Value::Null)
    }
    fn s(&self, i: usize) -> &str {
        self.value(i)
            .as_str()
            .unwrap_or_else(|| fail(&format!("argument {i} is no string")))
    }
    fn os(&self, i: usize) -> Option<&str> {
        self.value(i).as_str()
    }
    fn n(&self, i: usize) -> i64 {
        self.value(i)
            .as_i64()
            .unwrap_or_else(|| fail(&format!("argument {i} is no whole number")))
    }
    fn on(&self, i: usize) -> Option<i64> {
        self.value(i).as_i64()
    }
    fn b(&self, i: usize) -> bool {
        self.value(i)
            .as_bool()
            .unwrap_or_else(|| fail(&format!("argument {i} is no boolean")))
    }
    fn e<T: DeserializeOwned>(&self, i: usize) -> T {
        serde_json::from_value(self.value(i).clone())
            .unwrap_or_else(|e| fail(&format!("argument {i}: {e}")))
    }
    fn oe<T: DeserializeOwned>(&self, i: usize) -> Option<T> {
        (!self.value(i).is_null()).then(|| self.e(i))
    }
}

/// Runs `words`.
pub fn run() {
    let mut text = String::new();
    if let Err(e) = std::io::stdin().read_to_string(&mut text) {
        fail(&format!("words: stdin: {e}"));
    }
    let calls: Vec<Call> =
        serde_json::from_str(&text).unwrap_or_else(|e| fail(&format!("words: {e}")));
    let lines: Vec<String> = calls.iter().map(line).collect();
    println!("{}", serde_json::to_string(&lines).expect("strings"));
}

fn line(call: &Call) -> String {
    let a = Args(&call.args);
    let unknown = || fail(&format!("words: no {} {}", call.of, call.name));
    match call.of.as_str() {
        "seat" => seat(Seat(call.lang), &call.name, &a).unwrap_or_else(unknown),
        "ui" => ui(Ui(call.lang), &call.name, &a).unwrap_or_else(unknown),
        "panel" => panel(Panel(call.lang), &call.name, &a).unwrap_or_else(unknown),
        "line" => match call.name.as_str() {
            "refusedLine" => words::refused_line(call.lang, a.e(0)).into(),
            "refusedRu" => words::refused_ru(a.oe(0), a.oe(1)).into(),
            "usedUp" => words::used_up(call.lang).into(),
            "tooFar" => words::too_far(call.lang).into(),
            "skillRu" => words::skill_ru(a.e(0)).into(),
            "conditionRu" => words::condition_ru(a.e(0)).into(),
            "plural" => words::plural(a.n(0), a.s(1), a.s(2), a.s(3)),
            "titled" => words::titled(a.s(0)),
            _ => unknown(),
        },
        _ => unknown(),
    }
}

fn seat(w: Seat, name: &str, a: &Args) -> Option<String> {
    Some(match name {
        "ownMoveLine" => w.own_move_line().into(),
        "choicesTitle" => w.choices_title().into(),
        "cardPrompt" => w.card_prompt().into(),
        "marked" => w.marked().into(),
        "othersChoice" => w.others_choice().into(),
        "ownMoveChoice" => w.own_move_choice(a.b(0), a.s(1), a.s(2), a.e(3)),
        "stillWaits" => w.still_waits(a.n(0)),
        "ownMoveFell" => w.own_move_fell(a.b(0)).into(),
        "moveMenu" => w.move_menu().into(),
        "endTurn" => w.end_turn().into(),
        "side" => w.side(a.e(0)).into(),
        "feet" => w.feet(a.n(0)),
        "nextTo" => w.next_to(a.s(0)),
        "toPlace" => w.to_place(a.s(0)),
        "stopsShort" => w.stops_short(a.n(0)),
        "move" => w.move_to(a.s(0), a.s(1)),
        "dashMove" => w.dash_move(a.s(0), a.s(1)),
        "walk" => w.walk().into(),
        "anotherTarget" => w.another_target().into(),
        "aimAt" => w.aim_at(a.s(0), a.s(1), a.s(2)),
        "takeRoad" => w.take_road(a.s(0), a.n(1)),
        "takeRoadFast" => w.take_road_fast(a.s(0), a.n(1)),
        "unexplored" => w.unexplored(a.n(0)),
        "unexploredFast" => w.unexplored_fast(a.n(0)),
        "moveOn" => w.move_on().into(),
        "pushOn" => w.push_on(a.os(0)),
        "makeCamp" => w.make_camp().into(),
        "takeRooms" => w.take_rooms().into(),
        "scout" => w.scout().into(),
        "recommended" => w.recommended(a.s(0)),
        "passedOverTitle" => w.passed_over_title().into(),
        "passedOver" => w.passed_over(a.s(0), a.s(1)),
        "journeyEnd" => w.journey_end().into(),
        "lastTurn" => w.last_turn(a.s(0)),
        "contractDone" => w.contract_done(a.s(0)),
        "earned" => w.earned(a.os(0), a.on(1)),
        "enoughXp" => w.enough_xp().into(),
        "moreXp" => w.more_xp(a.n(0)),
        "partyKept" => w.party_kept().into(),
        "onTheRoad" => w.on_the_road().into(),
        "yourCaravan" => w.your_caravan().into(),
        "merchantDecides" => w.merchant_decides().into(),
        "bladesDecide" => w.blades_decide().into(),
        "noSuchNumber" => w.no_such_number().into(),
        "saidAtTable" => w.said_at_table().into(),
        "levelUp" => w.level_up().into(),
        "levelUpHint" => w.level_up_hint().into(),
        "levelTitle" => w.level_title(a.n(0), a.s(1), a.on(2)),
        "levelUpLine" => w.level_up_line(a.n(0)),
        "pickRange" => w.pick_range(a.n(0)),
        "yourTurn" => w.your_turn().into(),
        "nothingToReact" => w.nothing_to_react().into(),
        "pickOrSay" => w.pick_or_say().into(),
        "sayOrOptions" => w.say_or_options().into(),
        "noSuchOnList" => w.no_such_on_list(a.n(0)),
        "stoppedShort" => w.stopped_short().into(),
        "movedShort" => w.moved_short(a.n(0), a.s(1), a.b(2)),
        "notAccepted" => w.not_accepted().into(),
        "notNow" => w.not_now().into(),
        "notUnderstood" => w.not_understood().into(),
        "notUnderstoodText" => w.not_understood_text().into(),
        "noSuchReaction" => w.no_such_reaction().into(),
        "noSuchReactionText" => w.no_such_reaction_text(a.n(0), a.n(1)),
        "surrender" => w.surrender().into(),
        "acceptSurrender" => w.accept_surrender(a.s(0)),
        "fightOn" => w.fight_on().into(),
        "surrenderHint" => w.surrender_hint().into(),
        "theNight" => w.the_night().into(),
        "theRoad" => w.the_road().into(),
        "notYet" => w.not_yet().into(),
        "pickOrEnter" => w.pick_or_enter(a.n(0)),
        "sheet" => w.sheet().into(),
        "where" => w.where_().into(),
        "map" => w.map().into(),
        "noMap" => w.no_map().into(),
        "options" => w.options().into(),
        "notYourTurn" => w.not_your_turn().into(),
        "optionsHint" => w.options_hint().into(),
        "noOptions" => w.no_options().into(),
        "log" => w.log().into(),
        "usage" => w.usage().into(),
        "suggestOn" => w.suggest_on().into(),
        "suggestOff" => w.suggest_off().into(),
        "ended" => w.ended(a.s(0), a.oe::<StopKind>(1)),
        _ => return None,
    })
}

fn ui(w: Ui, name: &str, a: &Args) -> Option<String> {
    Some(match name {
        "dm" => w.dm().into(),
        "toYou" => w.to_you().into(),
        "speechTo" => w.speech_to(a.os(0)),
        "dmAsks" => w.dm_asks().into(),
        "reaction" => w.reaction().into(),
        "notAccepted" => w.not_accepted().into(),
        "runOver" => w.run_over().into(),
        "minutes" => w.minutes(a.n(0)),
        "commandHelp" => w.command_help(a.e::<Command>(0)).into(),
        "noCommand" => w.no_command(a.s(0), a.s(1)),
        "busy" => w.busy().into(),
        "elsewhere" => w.elsewhere().into(),
        "answerYesNo" => w.answer_yes_no().into(),
        "yes" => w.yes().into(),
        "no" => w.no().into(),
        "help" => w.help().into(),
        "wait" => w.wait(a.os(0), a.on(1)),
        "dmThinking" => w.dm_thinking().into(),
        "thinking" => w.thinking(a.s(0)),
        "engineStarting" => w.engine_starting().into(),
        "sendLine" => w.send_line().into(),
        "waitingForPhone" => w.waiting_for_phone().into(),
        "phoneSignedOut" => w.phone_signed_out().into(),
        "stoppingFor" => w.stopping_for(a.s(0)),
        "timeLimit" => w.time_limit(a.n(0)),
        "stoppedAtHost" => w.stopped_at_host().into(),
        _ => return None,
    })
}

fn panel(w: Panel, name: &str, a: &Args) -> Option<String> {
    Some(match name {
        "explore" => w.explore().into(),
        "foes" => w.foes().into(),
        "party" => w.party().into(),
        "round" => w.round(a.n(0)),
        "yourTurn" => w.your_turn().into(),
        "turnOf" => w.turn_of(a.s(0)),
        "upIn" => w.up_in(a.n(0)),
        "next" => w.next(a.s(0)),
        "stale" => w.stale().into(),
        "more" => w.more(a.n(0)),
        "fallen" => w.fallen(a.s(0)),
        "hp" => w.hp(a.n(0), a.n(1)),
        "temp" => w.temp(a.n(0)),
        "concentrating" => w.concentrating(a.s(0)),
        "inReach" => w.in_reach().into(),
        "feet" => w.feet(a.n(0)),
        "sides" => w.sides(a.e(0)).into(),
        "health" => w.health(a.e(0)).into(),
        "condition" => w.condition(a.e(0)),
        "life" => w.life(a.e(0)),
        "used" => w.used().into(),
        "free" => w.free().into(),
        "left" => w.left(a.n(0)),
        "action" => w.action().into(),
        "bonusAction" => w.bonus_action().into(),
        "reactionWord" => w.reaction_word().into(),
        "movementLeft" => w.movement_left(a.n(0), a.n(1)),
        "slot" => w.slot(a.n(0)),
        "moveCard" => w.move_card().into(),
        "endTurnCard" => w.end_turn_card().into(),
        _ => return None,
    })
}

fn fail(message: &str) -> ! {
    eprintln!("{message}");
    std::process::exit(2)
}
