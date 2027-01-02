//! An AI player's words to a foe on its own turn in a fight (AGT-221), with no model: a scripted
//! Maren and a scripted Narrator on `word_won_yard`, brought to Maren's first turn by the requests
//! the contract fixture `word_won.jsonl` recorded.

use super::*;
use crate::agents::{BoxFuture, DmAgent, PlayerAgent, PlayerWake, WakeResult};
use crate::engine::GameEngine;
use crate::state::TableOptions;
use crate::tools::{DmTools, PlayerTools};

const FIXTURE: &str = include_str!("../../../../contract/fixtures/word_won.jsonl");

/// Calls to Gritch on its first wake, tries to again, and ends its turn on the next.
#[derive(Default)]
struct Calls {
    briefs: Mutex<Vec<String>>,
}

struct Maren(Handle, Arc<Calls>);

impl PlayerAgent for Maren {
    fn handle(&self) -> &Handle {
        &self.0
    }

    fn wake<'a>(
        &'a self,
        wake: PlayerWake,
        briefing: &'a [BriefingLine],
        tools: &'a Arc<PlayerTools>,
    ) -> BoxFuture<'a, WakeResult> {
        Box::pin(async move {
            assert_eq!(wake, PlayerWake::CombatTurn, "{} was woken", self.0.0);
            let first = {
                let mut briefs = self.1.briefs.lock().unwrap();
                briefs.push(render(briefing));
                briefs.len() == 1
            };
            if first {
                let friend = tools.call_to("bren", "Hold on!").await?;
                assert!(!friend.ok, "{}", friend.text);
                let called = tools.call_to("gritch", "Lay it down, Gritch.").await?;
                assert!(called.ok, "{}", called.text);
            } else {
                let again = tools.call_to("gritch", "Please.").await?;
                assert!(!again.ok, "called twice in one turn: {}", again.text);
                assert!(tools.end_turn().await?.ok);
            }
            Ok(None)
        })
    }
}

/// A Narrator who answers a call with a check when `rolls`, or else in words alone.
struct Answers {
    rolls: bool,
    asked: Mutex<Vec<String>>,
}

impl DmAgent for Answers {
    fn wake<'a>(
        &'a self,
        wake: DmWake,
        briefing: &'a [BriefingLine],
        tools: &'a Arc<DmTools>,
    ) -> BoxFuture<'a, WakeResult> {
        Box::pin(async move {
            if wake == DmWake::MapCombat {
                self.asked.lock().unwrap().push(render(briefing));
                if self.rolls {
                    let check =
                        json!({"kind": "influence", "target": "gritch", "skill": "persuasion"});
                    let rolled = tools.request_check("maren", &check, None).await?;
                    assert!(rolled.ok, "{}", rolled.text);
                }
                let told = tools.narrate("Gritch spits into the mud.", None).await?;
                assert!(told.ok, "{}", told.text);
            }
            Ok(None)
        })
    }
}

/// Plays Maren's first turn, and gives her briefings, the Narrator's and the log since.
async fn maren_calls(rolls: bool) -> (Vec<String>, Vec<String>, Vec<Event>) {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../nat20-api-server/data");
    let engine = GameEngine::start("table", &dir, Some(102))
        .await
        .expect("the engine");
    let (maren, bren) = (Handle("maren".into()), Handle("bren".into()));
    let options = TableOptions::new(Arc::new(engine), None, vec![maren.clone(), bren.clone()]);
    let (game, emits) = GameState::new(options);
    tokio::spawn(crate::state::write_out(emits, None, None, None));
    let calls = Arc::new(Calls::default());
    let dm = Arc::new(Answers {
        rolls,
        asked: Mutex::default(),
    });
    let agents = [&maren, &bren]
        .map(|h| Arc::new(Maren(h.clone(), calls.clone())) as Arc<dyn PlayerAgent>)
        .to_vec();
    let table = TableLoop::new(LoopOptions::new(game, dm.clone(), agents, None));
    for line in FIXTURE.lines().skip(1) {
        if table.is_turn_of(&maren) {
            break;
        }
        let line: Value = serde_json::from_str(line).expect("a fixture line");
        if line["response"]["ok"] == false {
            continue;
        }
        let mut request = line["request"].clone();
        let viewer = request["viewer"].as_str().unwrap_or("dm").to_owned();
        let fields = request.as_object_mut().expect("a request");
        for key in ["id", "v", "viewer"] {
            fields.remove(key);
        }
        let answer = table.observed(&viewer, request).await.expect("an answer");
        assert!(answer.ok, "{answer:?}");
    }
    assert!(table.is_turn_of(&maren), "Maren's turn");
    let since = table.log_head();
    for _ in 0..4 {
        if table.turn_over(&maren, since).await.expect("the log") {
            break;
        }
        let awaiting = table.awaiting();
        table.answer_engine(awaiting).await.expect("a step");
    }
    assert!(table.turn_over(&maren, since).await.expect("the log"));
    assert_eq!(table.table(|s| s.fallbacks), 0);
    let events = table.events_since(since).await.expect("the log");
    let briefs = calls.briefs.lock().unwrap().clone();
    let asked = dm.asked.lock().unwrap().clone();
    (briefs, asked, events)
}

/// The Narrator hears her words and whom they are for, the check takes her action, and she gets
/// what is left of her turn.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_call_to_a_foe_is_answered_in_the_turn() {
    let (briefs, asked, events) = maren_calls(true).await;
    assert_eq!((briefs.len(), asked.len()), (2, 1), "{briefs:?}");
    assert!(asked[0].contains("Lay it down, Gritch."), "{}", asked[0]);
    assert!(asked[0].contains("maren called to gritch"), "{}", asked[0]);
    assert!(briefs[0].contains("melee_attack"), "{}", briefs[0]);
    assert!(!briefs[1].contains("melee_attack"), "{}", briefs[1]);
    assert!(briefs[1].contains("spits into the mud"), "{}", briefs[1]);
    let rolled = |e: &&Event| matches!(e.kind, EventKind::CheckResolved { .. });
    assert_eq!(events.iter().filter(rolled).count(), 1);
}

/// Words that need no roll leave the action, and she acts on it.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_call_answered_in_words_costs_no_action() {
    let (briefs, asked, _) = maren_calls(false).await;
    assert_eq!((briefs.len(), asked.len()), (2, 1), "{briefs:?}");
    assert!(briefs[1].contains("melee_attack"), "{}", briefs[1]);
}
