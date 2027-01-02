//! A pack seated by role at the table (CON-154; rules S3 to S6 of
//! `docs/design/prologue-party-and-handoff-design.md`): the table carries the company and joins
//! whoever a scene's header adds, and a joiner is nobody's to hear or play until the Narrator
//! introduces them. The small pack of the reader's tests, a real engine, no model.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, PoisonError};

use nat20_api_contract::Side;
use nat20_api_server::template::TRADES;

use super::*;
use crate::agents::{BoxFuture, DmAgent, PlayerAgent, PlayerWake, Seat, WakeResult};
use crate::briefing::render;
use crate::engine::GameEngine;
use crate::made_hero::{PartyByRole, party_by_role};
use crate::pack::characters::read_character_in;
use crate::pack::company::Seating;
use crate::pack::company::tests::Small;
use crate::pack::load::TrialHeroes;
use crate::pack::read::{name_the_one_who_left, read_skeleton, read_text_scenes};
use crate::scripted::{ScriptedSeat, SeatPolicy};
use crate::state::{GameState, TableOptions};
use crate::tools::{Bringing, FightTerms, PlayerTools, TextSceneTerms};
use crate::transcript::DmWake;

/// An AI player who counts its wakes and says nothing, and would react in a fight.
pub(super) struct Counted(Handle, AtomicUsize);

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

/// A Narrator who keeps each scene opening's brief and does nothing.
#[derive(Default)]
struct Heard(Mutex<Vec<String>>);

impl Heard {
    fn openings(&self) -> Vec<String> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

impl DmAgent for Heard {
    fn wake<'a>(
        &'a self,
        wake: DmWake,
        briefing: &'a [BriefingLine],
        _tools: &'a Arc<DmTools>,
    ) -> BoxFuture<'a, WakeResult> {
        if wake == DmWake::SceneOpen {
            let mut openings = self.0.lock().unwrap_or_else(PoisonError::into_inner);
            openings.push(render(briefing));
        }
        Box::pin(async { Ok(None) })
    }
}

/// The small pack with its scene files written, a level 1 hero of every trade, and the
/// Narrator of the tables it makes.
pub(super) struct Studio {
    pub(super) small: Small,
    pub(super) heroes: TrialHeroes,
    heard: Arc<Heard>,
}

/// What a live table's cast says of a saved party's dead (API-122).
const FALLEN: &str = "Nell died before this story began and is not in the party.";

impl Studio {
    pub(super) fn new(name: &str) -> Self {
        let small = Small::new(name);
        let report = small.load();
        assert!(report.problems.is_empty(), "{report:#?}");
        let trades: Vec<(&'static str, PartyByRole)> = TRADES
            .iter()
            .map(|trade| (*trade, party_by_role(trade).expect("a seat for the trade")))
            .collect();
        let heroes = TrialHeroes::stand(&trades).expect("the heroes");
        let heard = Arc::new(Heard::default());
        Self {
            small,
            heroes,
            heard,
        }
    }

    /// A table of the small pack for a hero of `trade`, the human's: the hero in the seat of
    /// the one who left, the three companions AI players who count their wakes. The pack reads
    /// as it does at a live table: its `role: left` person has the name of the one who left.
    async fn table(&self, trade: &str) -> (Arc<TableLoop>, Seating, Vec<Arc<Counted>>) {
        let engine = GameEngine::start("company", &self.small.pack(), Some(1))
            .await
            .expect("the engine");
        let sat = Sat {
            engine: Arc::new(engine),
            dm: self.heard.clone(),
            seat: None,
        };
        let made = self.options(trade, sat);
        (TableLoop::new(made.lo), made.seating, made.counted)
    }

    /// The seating of the small pack for a hero of `trade`.
    pub(super) fn seating(&self, trade: &str) -> Seating {
        let dir = self.small.pack();
        let scenes = read_text_scenes(&dir).expect("the scenes");
        let adventure = read_skeleton(&dir).expect("the skeleton");
        let hero = self.heroes.of(trade).expect("the trade's hero");
        Seating::of(&adventure, &scenes, trade, hero, &self.small.characters())
            .expect("the companions' builds")
            .expect("a pack seated by role")
    }

    /// What [`Studio::table`]'s loop is made with, on `sat`'s engine, Narrator and seat.
    pub(super) fn options(&self, trade: &str, sat: Sat) -> Made {
        self.options_played(trade, sat, true)
    }

    /// [`Studio::options`] with the person at the hero's seat (`human`), or with an AI player
    /// there, at a table nobody sits at (CON-92): then the hero's player is the first counted.
    pub(super) fn options_played(&self, trade: &str, sat: Sat, human: bool) -> Made {
        let dir = self.small.pack();
        let scenes = read_text_scenes(&dir).expect("the scenes");
        let mut adventure = read_skeleton(&dir).expect("the skeleton");
        let seating = self.seating(trade);
        let mut ais: Vec<Handle> = seating.companions().map(|h| Handle(h.into())).to_vec();
        let left = seating.route.left;
        if !human {
            ais.insert(0, Handle(left.into()));
        }
        let hero = human.then(|| Handle(left.into()));
        let mut options = TableOptions::new(sat.engine, hero, ais.clone());
        options.seated = human;
        let (game, emits) = GameState::new(options);
        let counted: Vec<Arc<Counted>> = ais
            .into_iter()
            .map(|h| Arc::new(Counted(h, AtomicUsize::new(0))))
            .collect();
        let players = counted
            .iter()
            .map(|c| c.clone() as Arc<dyn PlayerAgent>)
            .collect();
        let passes =
            || Arc::new(ScriptedSeat::new(left, vec![], SeatPolicy::Pass, &[])) as Arc<dyn Seat>;
        let seat = human.then(|| sat.seat.unwrap_or_else(passes));
        let mut lo = LoopOptions::new(game, sat.dm, players, seat);
        let characters = self.small.characters();
        let gone = read_character_in(&characters, left).expect("the card of the one who left");
        name_the_one_who_left(&mut adventure, &gone.header);
        lo.stat_blocks = adventure.stat_blocks.clone();
        lo.text_scenes = TextSceneTerms::of_pack(&scenes, &adventure.npcs);
        lo.route_line = Some(seating.route_line_in("Hero", &characters));
        lo.fallen_line = Some(FALLEN.into());
        lo.seating = Some(seating.clone());
        Made {
            lo,
            seating,
            counted,
            emits,
        }
    }
}

/// A table of the small pack, not yet a loop.
pub(super) struct Made {
    pub(super) lo: LoopOptions,
    pub(super) seating: Seating,
    pub(super) counted: Vec<Arc<Counted>>,
    /// The table's outbox: a table that runs has `write_out` read it.
    pub(super) emits: tokio::sync::mpsc::UnboundedReceiver<crate::state::Emit>,
}

/// Whose table it is: the engine, the Narrator, and the human's seat (one who passes when none).
pub(super) struct Sat {
    pub(super) engine: Arc<dyn crate::state::TableEngine>,
    pub(super) dm: Arc<dyn DmAgent>,
    pub(super) seat: Option<Arc<dyn Seat>>,
}

impl TableLoop {
    /// The Narrator loads `scene`, listing `party`; what he reads back.
    pub(super) async fn loads(&self, scene: &str, party: Option<&[String]>) -> String {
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

    /// What the Narrator sees of `handle`: its name and side.
    async fn seen_as(&self, handle: &str) -> (String, Side) {
        let Some(State::Dm { creatures, .. }) = self.dm_state().await.expect("the state") else {
            panic!("no scene is loaded");
        };
        let found = creatures.into_iter().find(|c| c.handle.0 == handle);
        let found = found.unwrap_or_else(|| panic!("{handle} is not in the scene"));
        (found.name, found.side)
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

/// Exit row d: the owner of the show stands under the entry's id with the name of the one who
/// left, neutral whatever the entry says; a fight that names them is refused with a retry, and
/// they are neutral still. The fighter's route, where the hero's handle is the owner's name,
/// and the cleric's.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_one_who_left_stands_neutral_and_is_nobodys_foe() {
    let studio = Studio::new("left");
    studio
        .small
        .skeleton(|s| s["stat_blocks"][0]["side"] = json!("hostile"));
    for (trade, name) in [("fighter", "Bren"), ("cleric", "Kit")] {
        let (table, seating, _) = studio.table(trade).await;
        let left = seating.route.left;
        assert_eq!(name.to_lowercase(), left, "{trade}");
        for scene in ["p1_quay", "p2_gate", "p3_yard"] {
            table.loads(scene, None).await;
        }

        // The Narrator stands the person the header names, beside the hero.
        let tools = &table.dm_tools;
        let placed = tools
            .place_creature(Bringing {
                entry: "knight_of_the_show",
                handle: "knight",
                near: Some(left),
                person: Some("show_owner"),
                ..Bringing::default()
            })
            .await
            .expect("answered");
        assert!(placed.ok, "{trade}: {}", placed.text);
        let owner = (name.to_string(), Side::Neutral);
        assert_eq!(table.seen_as("show_owner").await, owner, "{trade}");
        // The hero in the seat keeps their own name, and the two are two creatures.
        assert_eq!(table.name_of(left).await, "Hero", "{trade}");
        assert_eq!(table.company().await.len(), 4, "{trade}");

        let before = table.table(|s| s.retries("dm"));
        let named = [left.to_string(), "show_owner".to_string()];
        let fight = tools.start_fight(&named, &FightTerms::default()).await;
        let fight = fight.expect("answered");
        assert!(!fight.ok, "{trade}: {}", fight.text);
        let why = "show_owner left the company and is nobody's foe";
        assert!(fight.text.contains(why), "{trade}: {}", fight.text);
        assert_eq!(table.table(|s| s.retries("dm")), before + 1, "{trade}");
        assert!(!table.in_combat(), "{trade}");
        assert_eq!(table.seen_as("show_owner").await, owner, "{trade}");
    }
}

/// Rule S9: every scene's opening tells the Narrator the route, since each scene's Narrator
/// starts from his notes alone; and with it who of a saved party is dead.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn every_opening_tells_the_narrator_the_route() {
    let studio = Studio::new("route");
    let (table, seating, _) = studio.table("cleric").await;
    assert_eq!(seating.route.left, "kit");
    table.loads("p1_quay", None).await;
    let opened = table.open_scene("p1_quay", false, &[], true).await;
    opened.expect("the first opening");
    table.loads("p2_gate", None).await;
    let opened = table.open_scene("p2_gate", false, &[], false).await;
    opened.expect("the second opening");
    let openings = studio.heard.openings();
    // A Narrator who says nothing is asked again, so a scene may open more than once.
    for scene in ["p1_quay", "p2_gate"] {
        let opens = format!("Scene {scene} is loaded.");
        assert!(openings.iter().any(|o| o.contains(&opens)), "{openings:#?}");
    }
    for told in openings {
        let route = "Kit is the one who left, and the hero Hero is a cleric in that seat. The headers' `saltmouth` is Bren;";
        assert!(told.contains(route), "{told}");
        // And who of a saved party is dead (API-122).
        assert!(told.contains(FALLEN), "{told}");
    }
}
