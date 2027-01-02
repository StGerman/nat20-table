//! One adventure after another at one table (CON-155; rules H3 to H6 of
//! `docs/design/prologue-party-and-handoff-design.md`, its exit rows e and f): which ends of a
//! run let the next adventure follow, what the seat is told, and what the hero brings to the
//! next adventure's first scene. The small pack of the reader's tests, then the Mill, on a real
//! engine at their site and a real party file; no model.

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, PoisonError};

use nat20_api_contract::{CreatureFull, LifeState, Side, State};
use nat20_seat_contract::{HumanPrompt, PlayerIntent};

use super::company_tests::{Sat, Studio};
use super::*;
use crate::agents::{BoxFuture, DmAgent, PlayerAgent, Seat, WakeResult};
use crate::briefing::render;
use crate::engine::GameEngine;
use crate::pack::read::{read_skeleton, read_text_scenes};
use crate::roster::{Party, PartyChoice};
use crate::scripted::{ScriptedPlayer, ScriptedPlayerPolicy, ScriptedSeat, SeatPolicy};
use crate::state::{GameState, StopKind, TableOptions, write_out};
use crate::tools::{Bringing, EndReason, FightTerms, TextSceneTerms};
use crate::transcript::DmWake;

/// The stat block of the foe the tests stand in the yard.
const OGRE: &str = "yard_ogre";

/// The small pack's scenes with the ending the walk takes out of each.
const WON: [(&str, &str); 3] = [
    ("p1_quay", "off_the_island"),
    ("p2_gate", "signed"),
    ("p3_yard", "yard_won"),
];

/// A Narrator who walks the pack: at each table turn he closes the scene on its ending and
/// loads the next, and after the last he ends the adventure; or turns it down at the first.
struct Walks {
    steps: Vec<(&'static str, &'static str)>,
    at: AtomicUsize,
    refuses: bool,
}

impl Walks {
    fn the_pack(refuses: bool) -> Arc<Walks> {
        Arc::new(Walks {
            steps: WON.to_vec(),
            at: AtomicUsize::new(0),
            refuses,
        })
    }
}

impl DmAgent for Walks {
    fn wake<'a>(
        &'a self,
        wake: DmWake,
        _briefing: &'a [BriefingLine],
        tools: &'a Arc<DmTools>,
    ) -> BoxFuture<'a, WakeResult> {
        Box::pin(async move {
            if wake != DmWake::TableTurn {
                return Ok(None);
            }
            if self.refuses {
                let refused = tools
                    .end_adventure("They walk away.", EndReason::TurnedDown)
                    .await?;
                assert!(refused.ok, "{}", refused.text);
                return Ok(None);
            }
            let at = self.at.fetch_add(1, Ordering::SeqCst);
            let closed = tools.end_scene(self.steps[at].1).await?;
            assert!(closed.ok, "{}", closed.text);
            match self.steps.get(at + 1) {
                Some((next, _)) => {
                    let loaded = tools.load_scene(next, None).await?;
                    assert!(loaded.ok, "{}", loaded.text);
                }
                None => {
                    let over = tools
                        .end_adventure("The road ends here.", EndReason::Finished)
                        .await?;
                    assert!(over.ok, "{}", over.text);
                }
            }
            Ok(None)
        })
    }
}

/// What happened at a table, in order: a level offered, a scene opened.
type Order = Arc<Mutex<Vec<&'static str>>>;

/// A Narrator who keeps each opening's brief and does nothing.
struct Opens {
    order: Order,
    briefs: Mutex<Vec<String>>,
}

impl DmAgent for Opens {
    fn wake<'a>(
        &'a self,
        wake: DmWake,
        briefing: &'a [BriefingLine],
        _tools: &'a Arc<DmTools>,
    ) -> BoxFuture<'a, WakeResult> {
        if wake == DmWake::SceneOpen {
            let mut order = self.order.lock().unwrap_or_else(PoisonError::into_inner);
            order.push("opens");
            let mut briefs = self.briefs.lock().unwrap_or_else(PoisonError::into_inner);
            briefs.push(render(briefing));
        }
        Box::pin(async { Ok(None) })
    }
}

/// The human who passes, whose seat keeps the run's last line and says when a level was offered.
struct Watched {
    person: ScriptedSeat,
    order: Order,
    ends: Mutex<Vec<TableEvent>>,
}

impl Watched {
    fn at(handle: &str, order: &Order) -> Arc<Watched> {
        Arc::new(Watched {
            person: ScriptedSeat::new(handle, vec![], SeatPolicy::Pass, &[]),
            order: order.clone(),
            ends: Mutex::new(Vec::new()),
        })
    }

    /// The one `end` line the seat was shown: its text, and the adventure it says follows.
    fn end(&self) -> (String, Option<String>) {
        let ends = self.ends.lock().unwrap_or_else(PoisonError::into_inner);
        match ends.as_slice() {
            [TableEvent::End { text, then, .. }] => (text.clone(), then.clone()),
            other => panic!("one end line, not {other:?}"),
        }
    }
}

impl Seat for Watched {
    fn show(&self, event: TableEvent) -> BoxFuture<'_, ()> {
        if matches!(event, TableEvent::End { .. }) {
            let mut ends = self.ends.lock().unwrap_or_else(PoisonError::into_inner);
            ends.push(event.clone());
        }
        self.person.show(event)
    }

    fn ask(&self, prompt: HumanPrompt) -> BoxFuture<'_, PlayerIntent> {
        if matches!(prompt, HumanPrompt::LevelUp {}) {
            let mut order = self.order.lock().unwrap_or_else(PoisonError::into_inner);
            order.push("level");
        }
        self.person.ask(prompt)
    }
}

/// The prologue's table: the small pack at its site, for a fighter's hero, on a party file.
struct Hour {
    studio: Studio,
    engine: Arc<GameEngine>,
    party: Party,
    rosters: PathBuf,
}

impl Hour {
    async fn new(name: &str) -> Hour {
        Hour::seeded(name, 1).await
    }

    /// The hour with its engine's dice on `seed`.
    async fn seeded(name: &str, seed: u32) -> Hour {
        let studio = Studio::new(name);
        // A foe the yard can be lost to: the small pack has none of its own.
        studio.small.skeleton(|s| {
            let blocks = s["stat_blocks"].as_array_mut().expect("stat blocks");
            blocks.push(json!({"id": OGRE, "monster": "ogre", "side": "hostile"}));
        });
        // The quay, where the hero stands alone, has an ending that closes the hour.
        studio.small.edit("scenes/p1_quay.md", |text| {
            let lost = "  - {id: off_the_island, xp: 50}\n  - {id: quay_lost, xp: 300}\ncloses: [quay_lost]\n";
            text.replace("  - {id: off_the_island, xp: 50}\n", lost)
        });
        let report = studio.small.load();
        assert!(report.problems.is_empty(), "{report:#?}");
        let dir = studio.small.pack();
        let adventure = read_skeleton(&dir).expect("the skeleton");
        let site = crate::live::site_of(&adventure).expect("the site");
        assert!(site.is_some(), "the small pack has a site");
        let rosters =
            std::env::temp_dir().join(format!("nat20-hand-off-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&rosters);
        let party = Party::open(&rosters, "party", PartyChoice::New).expect("the party");
        let engine = GameEngine::start_with_roster("hour", &dir, Some(seed), site, None, None);
        let engine = Arc::new(engine.await.expect("the engine"));
        Hour {
            studio,
            engine,
            party,
            rosters,
        }
    }

    /// The loop of the prologue with `dm` and `seat`, its last scene `finale`, and the writer
    /// that shows the seat what the table says.
    fn table(
        &self,
        dm: Arc<dyn DmAgent>,
        seat: Option<Arc<dyn Seat>>,
        finale: &str,
    ) -> (LoopOptions, tokio::task::JoinHandle<Result<(), String>>) {
        let sat = Sat {
            engine: self.engine.clone(),
            dm,
            seat: seat.clone(),
        };
        let mut made = self.studio.options("fighter", sat);
        made.lo.finale = Some(finale.into());
        let writer = tokio::spawn(write_out(made.emits, None, None, seat));
        (made.lo, writer)
    }

    /// [`Hour::table`] at a table nobody sits at: an AI player plays the hero (CON-92).
    fn table_of_ais(
        &self,
        dm: Arc<dyn DmAgent>,
        finale: &str,
    ) -> (LoopOptions, tokio::task::JoinHandle<Result<(), String>>) {
        let (engine, seat) = (self.engine.clone(), None);
        let sat = Sat { engine, dm, seat };
        let mut made = self.studio.options_played("fighter", sat, false);
        made.lo.finale = Some(finale.into());
        let writer = tokio::spawn(write_out(made.emits, None, None, None));
        (made.lo, writer)
    }

    /// The hook a live game gives its loop: the party saved; `fails` refuses instead.
    fn then(&self, fails: Option<NoNext>, asked: &Arc<AtomicUsize>) -> Then {
        let (party, engine, asked) = (self.party.clone(), self.engine.clone(), asked.clone());
        let ready: Ready = Arc::new(move || {
            let (party, engine, fails) = (party.clone(), engine.clone(), fails.clone());
            asked.fetch_add(1, Ordering::SeqCst);
            Box::pin(async move {
                if let Some(why) = fails {
                    return Err(why);
                }
                let saved = party.save(&engine, "hour").await;
                saved.map(|_| ()).map_err(NoNext::NotSaved)
            })
        });
        Then {
            title: "The Silent Mill".into(),
            ready,
        }
    }

    /// The table in the yard, the Narrator's wake begun: the three scenes loaded, none ended.
    async fn in_the_yard(&self, finale: &str) -> Arc<TableLoop> {
        let (lo, _writer) = self.table(Arc::new(Opens::quiet()), None, finale);
        let table = TableLoop::new(lo);
        for (scene, _) in WON {
            table.loads(scene, None).await;
        }
        table.dm_tools.start_wake();
        table
    }
}

impl Drop for Hour {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.rosters);
    }
}

impl Opens {
    fn quiet() -> Opens {
        Opens {
            order: Order::default(),
            briefs: Mutex::new(Vec::new()),
        }
    }
}

/// A party creature at 0 Hit Points: down, dying or dead.
fn fell(creature: &CreatureFull) -> bool {
    creature.hp == 0
}

impl TableLoop {
    /// Whether the adventure that follows may open (rule H3).
    async fn follows_on(&self) -> bool {
        self.dm_tools.goes_on().await.expect("the engine answers")
    }

    /// The party as the Narrator sees it.
    async fn party_now(&self) -> Vec<CreatureFull> {
        let Some(State::Dm { creatures, .. }) = self.dm_state().await.expect("the state") else {
            panic!("no scene is loaded");
        };
        let party = creatures.into_iter().filter(|c| c.side == Side::Party);
        party.collect()
    }

    /// An Ogre beside each of `victims`, and a fight between them and everyone of the party
    /// still up. The engine plays the Ogres and rolls every blow; each turn the party gets is
    /// passed, until `done` holds of the party or the fight ends by itself, as it does when the
    /// last of the party is down. In a fight still on, the Ogres then leave.
    async fn beaten(&self, victims: &[&str], done: impl Fn(&[CreatureFull]) -> bool) {
        let mut fighting: Vec<String> = Vec::new();
        for victim in victims {
            let ogre = format!("ogre_by_{victim}");
            let placed = self.dm_tools.place_creature(Bringing {
                entry: OGRE,
                handle: &ogre,
                near: Some(victim),
                ..Bringing::default()
            });
            let placed = placed.await.expect("answered");
            assert!(placed.ok, "{victim}: {}", placed.text);
            fighting.push(ogre);
        }
        let up = self.party_now().await.into_iter().filter(|c| !fell(c));
        fighting.extend(up.map(|c| c.handle.0));
        let terms = FightTerms {
            flee: true,
            ..FightTerms::default()
        };
        let fight = self.dm_tools.start_fight(&fighting, &terms).await;
        let fight = fight.expect("answered");
        assert!(fight.ok, "{}", fight.text);
        // An Ogre hits a level 1 character about every other turn: this is far more than it takes.
        for _ in 0..600 {
            let state = self.observed("dm", json!({"cmd": "get_state"})).await;
            let (prompt_id, actor) = match state.expect("the state").awaiting {
                Awaiting::Action { prompt_id, actor } => (prompt_id, actor),
                // An Ogre that walks from one of the party to the next leaves a reach: let it go.
                Awaiting::Reaction {
                    prompt_id, actor, ..
                } => {
                    let pass = json!({"cmd": "react", "actor": actor.0, "prompt_id": prompt_id.0});
                    let passed = self.observed("dm", pass).await.expect("answered");
                    assert!(passed.ok, "{:?}", passed.error);
                    continue;
                }
                _ => return,
            };
            if done(&self.party_now().await) {
                let ended = json!({"cmd": "end_combat", "reason": "fled"});
                let ended = self.observed("dm", ended).await.expect("answered");
                assert!(ended.ok, "{:?}", ended.error);
                return;
            }
            let pass = json!({"cmd": "end_turn", "actor": actor.0, "prompt_id": prompt_id.0});
            let passed = self.observed("dm", pass).await.expect("answered");
            assert!(passed.ok, "{:?}", passed.error);
        }
        panic!("the Ogres never got there: {:?}", self.party_now().await);
    }

    /// The Narrator closes the scene on `ending`, then ends the adventure.
    async fn ends_after(&self, ending: &str) {
        let closed = self.dm_tools.end_scene(ending).await.expect("answered");
        assert!(closed.ok, "{}", closed.text);
        let over = self
            .dm_tools
            .end_adventure("The end.", EndReason::Finished)
            .await;
        let over = over.expect("answered");
        assert!(over.ok, "{}", over.text);
    }
}

/// Exit row e, the table's half: the next adventure follows a run that ended in play after its
/// last scene with the hero alive, and no run that was turned down, stopped or cut, or whose
/// hero died.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_next_adventure_follows_only_a_run_that_ended_in_play() {
    let hour = Hour::new("ended").await;
    let table = hour.in_the_yard("p3_yard").await;
    assert!(!table.follows_on().await, "the run is not over");
    table.ends_after("yard_won").await;
    assert!(table.follows_on().await);

    // The hero died in the yard: the party is closed, whatever the run's last line says. The
    // Ogre only fells them; whether they then die or steady is the engine's death saves, so the
    // yard is fought on one seed after another until the dice take the hero.
    let mut died = None;
    for seed in 1..=20 {
        let hour = Hour::seeded(&format!("died-{seed}"), seed).await;
        let table = hour.in_the_yard("p3_yard").await;
        let hero = table.human().expect("the hero").0;
        let dead = |party: &[CreatureFull]| {
            let hero = party.iter().find(|c| c.handle.0 == hero);
            hero.is_some_and(|c| c.life_state == LifeState::Dead)
        };
        table.beaten(&[&hero], dead).await;
        if dead(&table.party_now().await) {
            died = Some((hour, table));
            break;
        }
    }
    let (_hour, table) = died.expect("on one seed of twenty the hero dies in the yard");
    table.ends_after("yard_won").await;
    assert!(!table.follows_on().await);

    // Turned down for good at the first scene.
    let hour = Hour::new("refused").await;
    let (lo, _writer) = hour.table(Arc::new(Opens::quiet()), None, "p3_yard");
    let table = TableLoop::new(lo);
    table.loads("p1_quay", None).await;
    table.dm_tools.start_wake();
    let refused = table
        .dm_tools
        .end_adventure("They walk away.", EndReason::TurnedDown)
        .await;
    assert!(refused.expect("answered").ok);
    assert!(!table.follows_on().await);

    // Stopped by its operator, by the time limit, by the plan's limit: the run was cut.
    for stop in [
        StopKind::Operator,
        StopKind::TimeLimit,
        StopKind::UsageLimit,
    ] {
        let hour = Hour::new("stopped").await;
        let table = hour.in_the_yard("p3_yard").await;
        table.end("stopped", Some(stop));
        assert!(!table.follows_on().await, "{stop:?}");
    }
}

/// Rule H3's other way: a pack goes on from a scene that is not its last with the whole party
/// down, only after an ending that scene's header lists under `closes`. The quay is such a
/// scene here, and the hero stands there alone: the fight ends the moment the hero is down, so
/// the hero lies at 0 Hit Points and is not dead.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_party_all_down_goes_on_only_after_an_ending_that_closes() {
    for (ending, follows) in [("quay_lost", true), ("off_the_island", false)] {
        let hour = Hour::new("down").await;
        let (lo, _writer) = hour.table(Arc::new(Opens::quiet()), None, "p3_yard");
        let table = TableLoop::new(lo);
        table.loads("p1_quay", None).await;
        table.dm_tools.start_wake();
        let hero = table.human().expect("the hero").0;
        // On their feet in a scene that is not the last, the adventure does not end.
        let early = table
            .dm_tools
            .end_adventure("The end.", EndReason::Finished)
            .await;
        assert!(!early.expect("answered").ok);
        table.beaten(&[&hero], |party| party.iter().all(fell)).await;
        let party = table.party_now().await;
        assert_eq!(party.len(), 1, "the hero alone: {party:?}");
        assert!(fell(&party[0]), "{party:?}");
        assert_ne!(party[0].life_state, LifeState::Dead, "down, not dead");
        table.ends_after(ending).await;
        assert_eq!(table.follows_on().await, follows, "{ending}");
    }
}

/// The seat hears of the next adventure only once the party is saved and taken: a run that was
/// turned down asks nothing, and a party that could not be saved, or that the next adventure
/// does not take, ends the game with a line that says so.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_seat_is_told_of_the_next_adventure_only_when_it_will_open() {
    let cases: [(bool, Option<NoNext>); 3] = [
        (true, None),
        (false, Some(NoNext::NotSaved("the disk is full".into()))),
        (false, Some(NoNext::NotTaken("bad_roster".into()))),
    ];
    for (refuses, fails) in cases {
        let hour = Hour::new("told").await;
        let order = Order::default();
        let seat = Watched::at(hour.studio.seating("fighter").route.left, &order);
        let asked = Arc::new(AtomicUsize::new(0));
        let shown: Arc<dyn Seat> = seat.clone();
        let (mut lo, writer) = hour.table(Walks::the_pack(refuses), Some(shown), "p3_yard");
        lo.then = Some(hour.then(fails.clone(), &asked));
        let table = TableLoop::new(lo);
        let report = table.run("p1_quay", None).await.expect("the run");
        drop(table);
        writer.await.expect("the writer").expect("the record");
        assert_eq!(report.stop, None);
        assert_eq!(report.then, None);
        let (text, then) = seat.end();
        assert_eq!(then, None);
        match fails {
            None => {
                assert_eq!(
                    asked.load(Ordering::SeqCst),
                    0,
                    "a refused run asks nothing"
                );
            }
            // Saved or not taken, what the hour gave is not saved: the seat is told that.
            Some(_) => {
                assert_eq!(
                    text,
                    "The next story, The Silent Mill, can't open now: the game failed to save what this story gave your hero and companions. The hero you made is kept."
                );
            }
        }
    }
}

/// The Mill's table for the party `hour` saved: the hero in the seat of the one who left, the
/// three companions beside, the loop told to offer the level that is owed. It opens its first
/// scene, in its first step, and stops.
async fn the_mill(hour: &Hour, order: &Order) -> (Arc<TableLoop>, Arc<Opens>, RunReport) {
    the_mill_played(hour, order, true).await
}

/// [`the_mill`] with the person at the hero's seat (`human`), or with an AI player there, at a
/// table nobody sits at (CON-92).
async fn the_mill_played(
    hour: &Hour,
    order: &Order,
    human: bool,
) -> (Arc<TableLoop>, Arc<Opens>, RunReport) {
    let mill = hour.studio.small.pack().with_file_name("the_silent_mill");
    let adventure = read_skeleton(&mill).expect("the Mill's skeleton");
    let scenes = read_text_scenes(&mill).expect("the Mill's scenes");
    let site = crate::live::site_of(&adventure).expect("the Mill's site");
    let saved = hour.party.as_saved().expect("the party file");
    let roster = saved.loaded.as_ref().expect("a saved party").roster.clone();
    let engine = GameEngine::start_with_roster("mill", &mill, Some(1), site, Some(&roster), None);
    let engine = Arc::new(engine.await.expect("the Mill takes the party"));
    let seating = hour.studio.seating("fighter");
    let mut ais: Vec<Handle> = seating.companions().map(|h| Handle(h.into())).to_vec();
    let left = seating.route.left;
    let hero = Handle(left.into());
    if !human {
        ais.insert(0, hero.clone());
    }
    let mut options = TableOptions::new(engine, human.then_some(hero), ais.clone());
    options.seated = human;
    let (game, emits) = GameState::new(options);
    let players = ais.iter().map(|h| {
        Arc::new(ScriptedPlayer::new(&h.0, ScriptedPlayerPolicy::default())) as Arc<dyn PlayerAgent>
    });
    let dm = Arc::new(Opens {
        order: order.clone(),
        briefs: Mutex::new(Vec::new()),
    });
    let seat = human.then(|| Watched::at(left, order) as Arc<dyn Seat>);
    let mut lo = LoopOptions::new(game, dm.clone(), players.collect(), seat.clone());
    lo.stat_blocks = adventure.stat_blocks.clone();
    lo.text_scenes = TextSceneTerms::of_pack(&scenes, &adventure.npcs);
    lo.cast = crate::made_hero::cast("fighter", &seating.hero).expect("the hero's seat");
    lo.level_up_first = true;
    lo.max_steps = 1;
    let writer = tokio::spawn(write_out(emits, None, None, seat));
    let table = TableLoop::new(lo);
    let first = adventure.scenes.first().expect("a first scene").id.clone();
    let report = table.run(&first, None).await.expect("the Mill's run");
    drop(writer);
    (table, dm, report)
}

/// Exit row f: after a scripted prologue the seat is told the Mill follows and shown no other
/// end; the party file holds what the hour gave; and the Mill's first scene has the hero at
/// level 2 with the experience, the purse and full Hit Points, the level offered before the
/// scene opened, and the Narrator's brief naming each deed the endings wrote. The scripted
/// human never takes a level in the prologue, as one whose party went down in the yard cannot.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_mill_opens_on_what_the_first_hour_gave() {
    let hour = Hour::new("gave").await;
    let order = Order::default();
    let left = hour.studio.seating("fighter").route.left;
    let seat = Watched::at(left, &order);
    let asked = Arc::new(AtomicUsize::new(0));
    let shown: Arc<dyn Seat> = seat.clone();
    let (mut lo, writer) = hour.table(Walks::the_pack(false), Some(shown), "p3_yard");
    lo.then = Some(hour.then(None, &asked));
    let table = TableLoop::new(lo);
    let report = table.run("p1_quay", None).await.expect("the run");
    assert_eq!(report.stop, None);
    assert_eq!(report.then.as_deref(), Some("The Silent Mill"));
    assert_eq!(asked.load(Ordering::SeqCst), 1, "asked once");
    let before = table.sheet_of(left).await;
    drop(table);
    writer.await.expect("the writer").expect("the record");
    let (_, then) = seat.end();
    assert_eq!(then.as_deref(), Some("The Silent Mill"));
    // The hour's three endings gave the level's worth, and nobody took it.
    assert_eq!(before.level, Some(1));
    let earned = before.xp.as_ref().expect("experience");
    assert!(earned.points >= 300 && earned.can_level_up, "{earned:?}");
    assert!(order.lock().unwrap().is_empty(), "no level in the hour");

    let (mill, dm, report) = the_mill(&hour, &order).await;
    assert_eq!(
        report.stop,
        Some(StopKind::Stalled),
        "it stops at its limit"
    );
    let hero = mill.sheet_of(left).await;
    assert_eq!(hero.name, "Hero");
    assert_eq!(hero.level, Some(2));
    let xp = hero.xp.as_ref().expect("experience");
    assert_eq!(xp.points, earned.points);
    assert!(!xp.can_level_up, "the level is taken: {xp:?}");
    assert_eq!(hero.purse, before.purse);
    // A Long Rest stands between the two, and the level's Hit Points come on top of it: the
    // hero opens the Mill whole (core #299).
    assert_eq!(before.hp, before.hp_max);
    assert!(hero.hp_max > before.hp_max, "{} Hit Points", hero.hp_max);
    assert_eq!(hero.hp, hero.hp_max);
    // The level was offered before the scene opened, and never after.
    let order = order.lock().unwrap().clone();
    assert_eq!(order.first(), Some(&"level"), "{order:?}");
    assert!(order[1..].iter().all(|o| *o == "opens"), "{order:?}");
    assert!(order.len() > 1, "the scene opened: {order:?}");
    // The Mill's Narrator is told what the world remembers of the hour (rule H6).
    let briefs = dm.briefs.lock().unwrap().clone();
    let brief = briefs.first().expect("the opening's brief");
    assert!(brief.contains("Deeds the world remembers:"), "{brief}");
    for deed in ["signed_the_paper", "yard_won"] {
        assert!(brief.contains(deed), "{deed}: {brief}");
    }
}

/// CON-92's last part, the hour's end: at a table nobody sits at, the adventure that follows
/// opens on the made hero an AI player plays, as it does on the human's. The scripted prologue
/// runs to its last scene, the party is saved once and the run names the Mill; a run the hero
/// did not live through, or one that was stopped, names nothing.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_next_adventure_follows_an_ai_players_hero() {
    let hour = Hour::new("ais").await;
    let asked = Arc::new(AtomicUsize::new(0));
    let (mut lo, writer) = hour.table_of_ais(Walks::the_pack(false), "p3_yard");
    lo.then = Some(hour.then(None, &asked));
    let table = TableLoop::new(lo);
    assert_eq!(table.human().ok(), None, "nobody sits at this table");
    let report = table.run("p1_quay", None).await.expect("the run");
    assert_eq!(report.stop, None);
    assert_eq!(report.then.as_deref(), Some("The Silent Mill"));
    assert_eq!(asked.load(Ordering::SeqCst), 1, "asked once");
    drop(table);
    writer.await.expect("the writer").expect("the record");
    let saved = hour.party.as_saved().expect("the party file");
    assert!(saved.loaded.is_some(), "the party is saved");

    // Stopped by its operator: the run was cut, and nothing follows.
    let hour = Hour::new("ais-stopped").await;
    let (lo, _writer) = hour.table_of_ais(Arc::new(Opens::quiet()), "p3_yard");
    let table = TableLoop::new(lo);
    for (scene, _) in WON {
        table.loads(scene, None).await;
    }
    table.dm_tools.start_wake();
    assert!(!table.follows_on().await, "the run is not over");
    table.end("stopped", Some(StopKind::Operator));
    assert!(!table.follows_on().await);

    // The hero died in the yard: whatever the run's last line says, nothing follows.
    let mut died = None;
    for seed in 1..=20 {
        let hour = Hour::seeded(&format!("ais-died-{seed}"), seed).await;
        let (lo, _writer) = hour.table_of_ais(Arc::new(Opens::quiet()), "p3_yard");
        let table = TableLoop::new(lo);
        for (scene, _) in WON {
            table.loads(scene, None).await;
        }
        table.dm_tools.start_wake();
        let hero = table.dm_tools.hero_seat().expect("the hero's seat").0;
        let dead = |party: &[CreatureFull]| {
            let hero = party.iter().find(|c| c.handle.0 == hero);
            hero.is_some_and(|c| c.life_state == LifeState::Dead)
        };
        table.beaten(&[&hero], dead).await;
        if dead(&table.party_now().await) {
            died = Some((hour, table));
            break;
        }
    }
    let (_hour, table) = died.expect("on one seed of twenty the hero dies in the yard");
    table.ends_after("yard_won").await;
    assert!(!table.follows_on().await);
}

/// CON-92's last part: at a table nobody sits at, the made hero is an AI player's, and no turn
/// is theirs before the scene opens. The level the first hour gave is taken there on the
/// recommended picks, so the hero opens the Mill at level 2 with nobody asked.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_ai_players_hero_takes_the_owed_level_before_the_mill_opens() {
    let hour = Hour::new("ai-hero").await;
    let order = Order::default();
    let left = hour.studio.seating("fighter").route.left;
    let seat = Watched::at(left, &order);
    let asked = Arc::new(AtomicUsize::new(0));
    let shown: Arc<dyn Seat> = seat.clone();
    let (mut lo, writer) = hour.table(Walks::the_pack(false), Some(shown), "p3_yard");
    lo.then = Some(hour.then(None, &asked));
    let table = TableLoop::new(lo);
    let report = table.run("p1_quay", None).await.expect("the run");
    assert_eq!(report.then.as_deref(), Some("The Silent Mill"));
    let before = table.sheet_of(left).await;
    assert_eq!(before.level, Some(1));
    drop(table);
    writer.await.expect("the writer").expect("the record");
    assert!(order.lock().unwrap().is_empty(), "no level in the hour");

    let (mill, _, report) = the_mill_played(&hour, &order, false).await;
    assert_eq!(
        report.stop,
        Some(StopKind::Stalled),
        "it stops at its limit"
    );
    let hero = mill.sheet_of(left).await;
    assert_eq!(hero.level, Some(2));
    let xp = hero.xp.as_ref().expect("experience");
    assert!(!xp.can_level_up, "the level is taken: {xp:?}");
    assert!(hero.hp_max > before.hp_max, "{} Hit Points", hero.hp_max);
    // The player was never woken for it, so it is no fallback of theirs.
    assert_eq!(report.fallbacks, 0, "no player left a choice open");
    // Nobody was asked for it at a seat, and the scene opened after it.
    let order = order.lock().unwrap().clone();
    assert!(!order.is_empty(), "the scene opened");
    assert!(order.iter().all(|o| *o == "opens"), "{order:?}");
}

impl TableLoop {
    /// The sheet of `handle`, as the Narrator reads it.
    async fn sheet_of(&self, handle: &str) -> nat20_api_contract::Sheet {
        let asked = json!({"cmd": "get_sheet", "actor": handle});
        let answer = self.request("dm", asked).await.expect("the sheet");
        human::sheet_of(answer.result).expect("a sheet")
    }
}
