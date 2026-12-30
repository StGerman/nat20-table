//! The morning's change of ready spells (API-111) at a real engine: a Wizard's player finds the
//! line among their own actions after a night, answers its steps, and the line is gone.

use std::sync::Mutex;

use futures_util::future::BoxFuture;
use nat20_seat_contract::{ChoiceAct, HumanPrompt, PlayerIntent, SeatCommand};

use super::*;
use crate::agents::Seat;
use crate::engine::GameEngine;
use crate::scripted::TrailDm;
use crate::seat_lines::SeatNames;
use crate::state::TableOptions;

/// A player who asks for the options, opens the change of spells, trades the first spell offered
/// for the first one listed, and keeps the rest.
#[derive(Default)]
pub(super) struct Sleeper {
    titles: Mutex<Vec<String>>,
    labels: Mutex<Vec<String>>,
    choices: Mutex<Vec<Choice>>,
    asked: Mutex<usize>,
}

impl Seat for Sleeper {
    fn show(&self, event: TableEvent) -> BoxFuture<'_, ()> {
        if let TableEvent::Options { title, choices, .. } = event {
            let labels = choices.iter().map(|c| c.label.clone());
            self.labels.lock().unwrap().extend(labels);
            self.titles.lock().unwrap().extend(title);
            *self.choices.lock().unwrap() = choices;
        }
        Box::pin(async {})
    }

    fn ask(&self, prompt: HumanPrompt) -> BoxFuture<'_, PlayerIntent> {
        let choices = self.choices.lock().unwrap();
        let mut asked = self.asked.lock().unwrap();
        let opens = |c: &&Choice| matches!(c.act, Some(ChoiceAct::PrepareSpells {}));
        let number = match prompt {
            HumanPrompt::LevelUp {} => {
                *asked += 1;
                // Line 1 is the recommended one, which keeps; line 2 keeps too.
                Some(if *asked <= 2 { 3 } else { 1 })
            }
            _ => choices.iter().find(opens).map(|c| c.number),
        };
        let answer = match number {
            Some(number) => PlayerIntent::Option { number },
            None => PlayerIntent::Command {
                name: SeatCommand::Options,
            },
        };
        Box::pin(async move { answer })
    }
}

/// The table of Bren the Wizard and Maren the Cleric the morning after a night in camp.
pub(super) async fn at_dawn(language: Language) -> (Arc<TableLoop>, Arc<Sleeper>) {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../nat20-api-server/data");
    let engine = GameEngine::start("table", &dir, Some(5))
        .await
        .expect("the engine");
    let (bren, maren) = (Handle("bren".into()), Handle("maren".into()));
    let mut options = TableOptions::new(Arc::new(engine), Some(bren.clone()), vec![maren]);
    options.seated = true;
    options.names = Some(SeatNames::new(language, Vec::new(), Default::default()));
    let (game, emits) = GameState::new(options);
    let seat = Arc::new(Sleeper::default());
    let shows = seat.clone() as Arc<dyn Seat>;
    tokio::spawn(crate::state::write_out(
        emits,
        None,
        None,
        Some(shows.clone()),
    ));
    let mut lo = LoopOptions::new(game, Arc::new(TrailDm::default()), vec![], Some(shows));
    lo.campaign = Some(CampaignLoop {
        party: vec![bren, Handle("maren".into())],
        day_limit: None,
        on_night: None,
        keeps_party: false,
        start_day: None,
    });
    let table = TableLoop::new(lo);
    let cast = json!([{"handle": "bren", "pregen": "wizard_l2"}]);
    for (who, command) in [
        (
            "dm",
            json!({"cmd": "load_scene", "scene_id": "vale_town", "cast": cast}),
        ),
        (
            "dm",
            json!({"cmd": "start_campaign", "party": ["bren", "maren"]}),
        ),
        (
            "bren",
            json!({"cmd": "rest_night", "actor": "bren", "where": "camp"}),
        ),
    ] {
        let answer = table.observed(who, command).await.expect("an answer");
        assert!(answer.ok, "{answer:?}");
    }
    (table, seat)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_wizards_player_changes_a_spell_in_the_morning() {
    let en = ["Keep Burning Hands", "Keep the rest", "Shield: "];
    let ru = ["Оставить «Огненные ладони»", "Остальное не менять", "Щит: "];
    for (language, title, told) in [
        (Language::En, "Your spells this morning: ", en),
        (Language::Ru, "Твои заклинания этим утром: ", ru),
    ] {
        let (table, seat) = at_dawn(language).await;
        let play = async {
            while *seat.asked.lock().unwrap() < 4 {
                let awaiting = table.awaiting();
                table.answer_engine(awaiting).await.expect("a step");
            }
        };
        tokio::time::timeout(Duration::from_secs(30), play)
            .await
            .expect("the change ends");
        assert_eq!(table.awaiting(), Awaiting::Idle);
        let titles = seat.titles.lock().unwrap().clone();
        let steps: Vec<_> = titles.iter().filter(|t| t.starts_with(title)).collect();
        assert_eq!(steps.len(), 4, "{titles:?}");
        let read = table
            .request("bren", json!({"cmd": "get_sheet", "actor": "bren"}))
            .await
            .expect("a sheet");
        let sheet = human::sheet_of(read.result).expect("a sheet");
        assert!(!sheet.can_change_spells);
        let labels = seat.labels.lock().unwrap().join("\n");
        // What was just changed is kept by "the rest", and the spell is no shield on an arm.
        for line in told {
            assert!(labels.contains(line), "{line} is not in\n{labels}");
        }
    }
}

/// An AI player is told once, at their first floor after the night.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_cleric_hears_of_the_morning_once() {
    let (table, _) = at_dawn(Language::En).await;
    let maren = Handle("maren".into());
    assert!(!table.may_change_spells(&maren).await.expect("a sheet"));
    table.st(|st| st.slept.insert(maren.clone()));
    assert!(table.may_change_spells(&maren).await.expect("a sheet"));
    assert!(!table.may_change_spells(&maren).await.expect("a sheet"));
}
