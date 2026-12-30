//! A pack seated by role at the table (CON-154; rules S3 to S6 of
//! `docs/design/prologue-party-and-handoff-design.md`): the table carries the company and joins
//! whoever a scene's header adds, and a joiner is nobody's to hear or play until the Narrator
//! introduces them. The small pack of the reader's tests, a real engine, no model.

use std::sync::atomic::{AtomicUsize, Ordering};

use nat20_api_contract::Side;
use nat20_api_server::template::TRADES;

use super::*;
use crate::agents::{BoxFuture, PlayerAgent, PlayerWake, Seat, WakeResult};
use crate::briefing::render;
use crate::engine::GameEngine;
use crate::made_hero::{PartyByRole, party_by_role};
use crate::pack::company::Seating;
use crate::pack::company::tests::Small;
use crate::pack::load::TrialHeroes;
use crate::pack::read::read_text_scenes;
use crate::scripted::{ScriptedSeat, SeatPolicy, TrailDm};
use crate::state::{GameState, TableOptions};
use crate::tools::PlayerTools;
use crate::transcript::DmWake;

/// An AI player who counts its wakes and says nothing, and would react in a fight.
struct Counted(Handle, AtomicUsize);

impl PlayerAgent for Counted {
    fn handle(&self) -> &Handle {
        &self.0
    }

    fn reacts(&self) -> bool {
        true
    }

    fn wake<'a>(
        &'a self,
        _wake: PlayerWake,
        _briefing: &'a [BriefingLine],
        _tools: &'a Arc<PlayerTools>,
    ) -> BoxFuture<'a, WakeResult> {
        self.1.fetch_add(1, Ordering::SeqCst);
        Box::pin(async { Ok(None) })
    }
}

/// The small pack with its scene files written, and a level 1 hero of every trade.
struct Studio {
    small: Small,
    heroes: TrialHeroes,
}

impl Studio {
    fn new(name: &str) -> Self {
        let small = Small::new(name);
        let report = small.load();
        assert!(report.problems.is_empty(), "{report:#?}");
        let trades: Vec<(&'static str, PartyByRole)> = TRADES
            .iter()
            .map(|trade| (*trade, party_by_role(trade).expect("a seat for the trade")))
            .collect();
        let heroes = TrialHeroes::stand(&trades).expect("the heroes");
        Self { small, heroes }
    }

    /// A table of the small pack for a hero of `trade`, the human's: the hero in the seat of
    /// the one who left, the three companions AI players who count their wakes.
    async fn table(&self, trade: &str) -> (Arc<TableLoop>, Seating, Vec<Arc<Counted>>) {
        let dir = self.small.pack();
        let scenes = read_text_scenes(&dir).expect("the scenes");
        let hero = self.heroes.of(trade).expect("the trade's hero");
        let seating = Seating::of(&scenes, trade, hero, &self.small.characters())
            .expect("the companions' builds")
            .expect("a pack seated by role");
        let engine = GameEngine::start("company", &dir, Some(1))
            .await
            .expect("the engine");
        let ais: Vec<Handle> = seating.companions().map(|h| Handle(h.into())).to_vec();
        let left = seating.route.left;
        let mut options =
            TableOptions::new(Arc::new(engine), Some(Handle(left.into())), ais.clone());
        options.seated = true;
        let (game, _emits) = GameState::new(options);
        let counted: Vec<Arc<Counted>> = ais
            .into_iter()
            .map(|h| Arc::new(Counted(h, AtomicUsize::new(0))))
            .collect();
        let players = counted
            .iter()
            .map(|c| c.clone() as Arc<dyn PlayerAgent>)
            .collect();
        let seat = ScriptedSeat::new(left, vec![], SeatPolicy::Pass, &[]);
        let mut lo = LoopOptions::new(
            game,
            Arc::new(TrailDm::default()),
            players,
            Some(Arc::new(seat) as Arc<dyn Seat>),
        );
        lo.seating = Some(seating.clone());
        (TableLoop::new(lo), seating, counted)
    }
}

impl TableLoop {
    /// The Narrator loads `scene`, listing `party`; what he reads back.
    async fn loads(&self, scene: &str, party: Option<&[String]>) -> String {
        let loaded = self.dm_tools.load_scene(scene, party).await;
        let loaded = loaded.expect("answered");
        assert!(loaded.ok, "{scene}: {}", loaded.text);
        self.new_events("dm", "watch").await.expect("the load");
        loaded.text
    }

    /// The party's handles in the engine, in its order.
    async fn company(&self) -> Vec<String> {
        let Some(State::Dm { creatures, .. }) = self.dm_state().await.expect("the state") else {
            panic!("no scene is loaded");
        };
        let party = creatures.into_iter().filter(|c| c.side == Side::Party);
        party.map(|c| c.handle.0).collect()
    }

    /// The name on `handle`'s sheet.
    async fn name_of(&self, handle: &str) -> String {
        let asked = json!({"cmd": "get_sheet", "actor": handle});
        let answer = self.request("dm", asked).await.expect("the sheet");
        human::sheet_of(answer.result).expect("a sheet").name
    }

    /// Who is not met: those in the scene, then those still ahead.
    fn unmet(&self) -> (Vec<String>, Vec<String>) {
        self.table(|s| {
            let of = |here: bool| -> Vec<String> {
                let of = s.unmet.iter().filter(|(_, h)| **h == here);
                of.map(|(h, _)| h.0.clone()).collect()
            };
            (of(true), of(false))
        })
    }
}

/// Exit row b: for each of the twelve trades the engine's party is one in the first scene, two
/// in the second and four from the third, with the right people, whoever the Narrator lists.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_table_seats_one_two_and_four_for_every_trade() {
    let studio = Studio::new("seats");
    for (i, trade) in TRADES.iter().enumerate() {
        let (table, seating, _) = studio.table(trade).await;
        let route = seating.route.clone();
        let (left, at_gate) = (route.left.to_string(), route.saltmouth.to_string());
        let ahead = route.halfway.map(String::from).to_vec();

        table.loads("p1_quay", None).await;
        assert_eq!(
            table.company().await,
            std::slice::from_ref(&left),
            "{trade}"
        );
        assert_eq!(table.name_of(&left).await, "Hero", "{trade}");
        let (held, later) = table.unmet();
        assert!(held.is_empty(), "{trade}: {held:?}");
        assert_eq!(later.len(), 3, "{trade}: {later:?}");

        // A Narrator who lists nobody still carries the hero, and the gate's companion joins.
        let told = table.loads("p2_gate", Some(&[])).await;
        assert_eq!(
            table.company().await,
            [left.clone(), at_gate.clone()],
            "{trade}"
        );
        assert!(told.contains(&format!("brought {at_gate} into")), "{told}");
        assert_eq!(table.unmet(), (vec![at_gate.clone()], ahead.clone()));

        // Every other trade's Narrator introduces nobody and ends the scene: the ending brings
        // the companion in. The rest leave it to the next load, which does.
        let ended = i % 2 == 0;
        if ended {
            let closed = table.dm_tools.end_scene("signed").await.expect("answered");
            assert!(closed.ok, "{}", closed.text);
            let came = format!("Nobody introduced {at_gate}");
            assert!(closed.text.contains(&came), "{}", closed.text);
            assert!(table.unmet().0.is_empty(), "{trade}");
        }

        // A Narrator who lists a companion the engine does not have yet carries nobody extra.
        let listed = [left.clone(), ahead[0].clone()];
        let told = table.loads("p3_yard", Some(&listed)).await;
        let mut four = vec![left.clone(), at_gate.clone()];
        four.extend(ahead.clone());
        assert_eq!(table.company().await, four, "{trade}");
        let came = format!("Nobody introduced {at_gate} in the scene before");
        assert_eq!(told.contains(&came), !ended, "{trade}: {told}");
        assert_eq!(table.unmet(), (ahead.clone(), vec![]), "{trade}");

        // Each companion is their own build's, and the hero is nobody's but the player's.
        assert_eq!(table.name_of(&left).await, "Hero", "{trade}");
        for who in seating.companions() {
            let name = table.name_of(who).await;
            assert_eq!(name.to_lowercase(), who, "{trade}: {who} is {name}");
        }
    }
}

/// Exit row c, the table's half: a joiner's player gets no input and the seat no name until
/// `companion_returns`, the first fight, the ending or the next load, and the Narrator's brief
/// says who is not met.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_joiner_is_nobodys_until_the_narrator_introduces_them() {
    let studio = Studio::new("held");
    let (table, seating, counted) = studio.table("fighter").await;
    let at_gate = Handle(seating.route.saltmouth.into());
    let [first, second] = seating.route.halfway.map(|h| Handle(h.into()));
    let seen = async |who: &Handle| match table.human_state().await.expect("the state") {
        Some(State::Player { others, .. }) => others.iter().any(|c| c.handle == *who),
        other => panic!("no player's state: {other:?}"),
    };
    let woken = || -> Vec<usize> {
        let woken = counted.iter().map(|c| c.1.load(Ordering::SeqCst));
        woken.collect()
    };
    let brief = || render(&table.dm_briefing(DmWake::Narrate, vec![], &[], vec![], vec![]));

    table.loads("p1_quay", None).await;
    table.loads("p2_gate", None).await;
    // In the scene, and nobody's: off the human's screen, no reaction, no notes at its close.
    assert!(!seen(&at_gate).await);
    assert!(table.reacting().is_empty());
    let told = brief();
    let here = format!("In this scene and not met yet: {}.", at_gate.0);
    assert!(told.contains(&here), "{told}");
    assert!(told.contains("Not with the company yet:"), "{told}");
    table.close_scene().await.expect("the scene's close");
    assert_eq!(woken(), [0, 0, 0]);

    // One still ahead is not the Narrator's to bring, nor to send away.
    let early = table.dm_tools.companion_returns(&first.0);
    assert!(
        !early.ok && early.text.contains("not in this scene"),
        "{early:?}"
    );
    let off = table
        .dm_tools
        .companion_leaves(&at_gate.0, "the quay", "to wait");
    assert!(!off.ok && off.text.contains("not been met"), "{off:?}");

    // The Narrator introduces the one at the gate: a player like any other from here.
    let met = table.dm_tools.companion_returns(&at_gate.0);
    assert!(met.ok, "{met:?}");
    assert!(seen(&at_gate).await);
    assert_eq!(table.reacting(), std::slice::from_ref(&at_gate));
    let theirs = table.player_briefing(&at_gate, []).await.expect("a brief");
    let theirs = render(&theirs);
    assert!(
        theirs.contains("You have just come into the story"),
        "{theirs}"
    );
    assert!(!theirs.contains("What happened:"), "{theirs}");
    assert!(!brief().contains("In this scene and not met yet"));
    table.close_scene().await.expect("the scene's close");
    assert_eq!(woken(), [1, 0, 0]);
    let again = table.dm_tools.companion_returns(&at_gate.0);
    assert!(!again.ok && again.text.contains("never left"), "{again:?}");

    // The yard's two wait the same way, and a fight that starts has them in it.
    table.loads("p3_yard", None).await;
    assert!(!seen(&first).await && !seen(&second).await);
    assert_eq!(table.reacting(), std::slice::from_ref(&at_gate));
    let head = table.events_since(0).await.expect("the log");
    let head = head.last().expect("the load").seq;
    table.meet_in_fight(head + 1);
    assert!(seen(&first).await && seen(&second).await);
    assert_eq!(table.reacting().len(), 3);
    assert!(!brief().contains("not met yet"));
    let heard = table.table(|s| s.drain_dm_inbox()).join("\n");
    assert!(heard.contains("the fight has them in it"), "{heard}");
}

/// A story that starts again in a later scene (CON-149) loads it straight after the first: the
/// table joins everyone that scene has, and only those who first stand in it wait to be met.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_story_that_starts_again_knows_who_was_met_before() {
    let studio = Studio::new("again");
    let (table, seating, _) = studio.table("wizard").await;
    let route = seating.route.clone();
    table.loads("p1_quay", None).await;
    let party = [route.left.to_string(), route.saltmouth.to_string()];
    let told = table.loads("p3_yard", Some(&party)).await;
    assert_eq!(table.company().await.len(), 4);
    let ahead = route.halfway.map(String::from).to_vec();
    assert_eq!(table.unmet(), (ahead, vec![]));
    assert!(
        !told.contains(&format!("brought {}", route.saltmouth)),
        "{told}"
    );
}
