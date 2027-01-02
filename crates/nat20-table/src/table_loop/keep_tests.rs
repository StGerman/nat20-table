//! A story is saved after every beat and opens where it stopped (CON-146), in scripted games of
//! the Mill and of the road to Wend.

use std::path::PathBuf;
use std::sync::atomic::{AtomicI64, AtomicU64, Ordering};

use nat20_seat_contract::{HumanPrompt, PlayerIntent};
use tokio::sync::{Notify, mpsc};
use tokio::task::JoinHandle;
use tokio_util::sync::CancellationToken;

use super::*;
use crate::agents::{BoxFuture, WakeResult};
use crate::live::{self, Cast, LiveOptions};
use crate::save::{SAVE_JSON, SCENE_SAVE_JSON, Save, SceneSave, SceneStart};
use crate::scripted::{
    ChainDm, RoadDm, ScriptedPlayer, ScriptedPlayerPolicy, ScriptedSeat, SeatPolicy, chain_scenes,
};
use crate::seat::{Past, SEAT_WIRE_JSONL, SeatConfig, SeatHandle, Unplayed};
use crate::state::write_out;

/// The human at a real seat, tape and all, who answers as the scripted one does.
struct AtTheSeat {
    seat: SeatHandle,
    person: Arc<ScriptedSeat>,
    /// How many times they were asked.
    asked: Arc<AtomicU64>,
}

impl Seat for AtTheSeat {
    fn show(&self, event: TableEvent) -> BoxFuture<'_, ()> {
        Box::pin(async move {
            self.person.show(event.clone()).await;
            self.seat.show(event).await;
        })
    }

    fn ask(&self, prompt: HumanPrompt) -> BoxFuture<'_, PlayerIntent> {
        Box::pin(async move {
            let asked = self.seat.ask_open(prompt.clone()).await;
            let id = asked.id().to_owned();
            self.seat.status().await;
            let mut answer = std::pin::pin!(asked.wait());
            // The struck beat's own answer comes at once, and nobody is asked again.
            if let Some(given) = futures_util::FutureExt::now_or_never(&mut answer) {
                return given;
            }
            self.asked.fetch_add(1, Ordering::SeqCst);
            let intent = self.person.ask(prompt).await;
            let frame = json!({"type": "intent", "id": id, "intent": intent});
            self.seat.frame(1, frame.to_string()).await;
            answer.await
        })
    }

    fn settled(&self) -> BoxFuture<'_, Vec<Unplayed>> {
        Seat::settled(&self.seat)
    }
}

/// A Narrator whose process dies in its `left`-th wake from now: that wake never ends.
struct Dies {
    dm: Arc<dyn DmAgent>,
    left: AtomicI64,
    dead: Notify,
}

impl DmAgent for Dies {
    fn wake<'a>(
        &'a self,
        wake: DmWake,
        briefing: &'a [BriefingLine],
        tools: &'a Arc<DmTools>,
    ) -> BoxFuture<'a, WakeResult> {
        Box::pin(async move {
            let said = self.dm.wake(wake, briefing, tools).await;
            if self.left.fetch_sub(1, Ordering::SeqCst) == 1 {
                self.dead.notify_one();
                std::future::pending::<()>().await;
            }
            said
        })
    }
}

/// A story, and those who play it: they outlive the process.
struct Story {
    cast: Cast,
    dir: PathBuf,
    dm: Arc<Dies>,
    players: Vec<Arc<dyn PlayerAgent>>,
    person: Arc<ScriptedSeat>,
    asked: Arc<AtomicU64>,
    /// The scene's start it goes on from.
    again: Option<Box<SceneSave>>,
    seed: u32,
}

/// One process of it.
struct Table {
    table: Arc<TableLoop>,
    engine: Arc<crate::engine::GameEngine>,
    writer: JoinHandle<Result<(), String>>,
    /// The seat, whose tape is whole once it is settled.
    seat: SeatHandle,
    _window: mpsc::Receiver<nat20_runtime::Outgoing>,
}

impl Story {
    fn new(adventure: &str, name: &str) -> Story {
        let cast = live::cast(&crate::pack::repo(), adventure, true).expect("the cast");
        let dir = std::env::temp_dir().join(format!(
            "nat20-keep-{adventure}-{name}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("the folder");
        let ais: Vec<String> = cast.ai.iter().map(|(h, _, _)| h.0.clone()).collect();
        let human = cast.human.clone().expect("a human").0;
        let mut party = ais.clone();
        party.push(human.clone());
        let road = cast.campaign.is_some();
        let dm: Arc<dyn DmAgent> = if road {
            Arc::new(RoadDm)
        } else {
            let scenes = chain_scenes(&cast.pack.adventure.scenes);
            Arc::new(ChainDm::new(scenes, party, &human))
        };
        let policy = if road {
            SeatPolicy::Caravan
        } else {
            SeatPolicy::Fight
        };
        let player = |h: &String| {
            let policy = ScriptedPlayerPolicy::default();
            Arc::new(ScriptedPlayer::new(h, policy)) as Arc<dyn PlayerAgent>
        };
        Story {
            dm: Arc::new(Dies {
                dm,
                left: AtomicI64::new(0),
                dead: Notify::new(),
            }),
            players: ais.iter().map(player).collect(),
            person: Arc::new(ScriptedSeat::new(&human, vec![], policy, &[])),
            asked: Arc::default(),
            again: None,
            seed: 3,
            cast,
            dir,
        }
    }

    /// A story of `adventure` that goes on from `save`.
    fn again(adventure: &str, name: &str, save: &SceneSave) -> Story {
        let mut story = Story::new(adventure, name);
        story.again = Some(Box::new(save.clone()));
        story
    }

    /// The scene save in its folder.
    fn scene_save(&self) -> SceneSave {
        match SceneSave::read(&self.dir).expect("the scene save") {
            SceneStart::Save(save) => *save,
            SceneStart::Another(by) => panic!("saved by {by:?}"),
        }
    }

    /// Sets the table: a new one, or the one its save stands for. It stops after `max_steps`.
    async fn sit(&self, max_steps: u64) -> Table {
        let (dir, cast) = (&self.dir, &self.cast);
        let save = dir.join(SAVE_JSON).exists().then(|| Save::read(dir));
        let save = save.map(|read| Box::new(read.expect("the save")));
        let past = save.as_ref().map(|save| Past::read(dir, save));
        let past = past.map(|p| p.expect("the seat")).unwrap_or_default();
        let config = SeatConfig {
            run: "r".into(),
            language: Language::En,
            handle: self.person.handle.0.clone(),
            title: String::new(),
            names: None,
            tape: Some(dir.join(SEAT_WIRE_JSONL)),
        };
        let seat = SeatHandle::reopen(config, past, CancellationToken::new());
        let (out, window) = mpsc::channel(100_000);
        seat.connect(1, out).await;
        let options = LiveOptions {
            seed: Some(self.seed),
            reopen: save,
            again: self.again.clone(),
            ..LiveOptions::for_seat(true)
        };
        let site = live::site_of(&cast.pack.adventure).expect("the site");
        let (engine, _) = live::start_engine(cast, &options, dir, site)
            .await
            .expect("the engine");
        live::create_tapes(dir).expect("the tapes");
        let mut at = live::table_options(cast, &engine, true, Language::En).expect("the table");
        at.clock = Some(Box::new(|| "now".into()));
        let (game, emits) = GameState::new(at);
        let handle = seat.clone();
        let seat: Arc<dyn Seat> = Arc::new(AtTheSeat {
            seat,
            person: self.person.clone(),
            asked: self.asked.clone(),
        });
        let lo = LoopOptions::new(
            game,
            self.dm.clone(),
            self.players.clone(),
            Some(seat.clone()),
        );
        let mut lo = live::loop_options(cast, &options, lo).expect("the loop");
        lo.run_dir = Some(dir.clone());
        lo.max_steps = max_steps;
        lo.saves = true;
        let table = TableLoop::new(lo);
        if let Some(save) = &options.reopen {
            live::reopen(&table, save, dir).expect("the story opens");
        }
        let writer = tokio::spawn(write_out(
            emits,
            Some(dir.join("transcript.jsonl")),
            Some(dir.join("inputs.jsonl")),
            Some(seat),
        ));
        Table {
            table,
            engine,
            writer,
            seat: handle,
            _window: window,
        }
    }

    /// Plays until the story ends or `max_steps` are taken: the page's last line says which.
    async fn play(&self, max_steps: u64) -> Option<StopKind> {
        let at = self.sit(max_steps).await;
        let first = live::first_scene(&self.cast).expect("a scene");
        let report = at.table.run(first, None).await.expect("the run");
        drop(at.table);
        at.writer.await.expect("the writer").expect("the record");
        at.seat.settled().await;
        let tape = std::fs::read_to_string(self.dir.join(SEAT_WIRE_JSONL)).expect("the tape");
        let last: Value = serde_json::from_str(tape.lines().last().expect("a line")).expect("JSON");
        assert_eq!(last["event"]["kind"], "end");
        let waits = report.stop.map(|_| json!("waits")).unwrap_or_default();
        assert_eq!(last["event"]["story"], waits);
        report.stop
    }

    /// Plays until the process dies in the Narrator's `wakes`-th wake; false when the story ended
    /// before that.
    async fn dies(&self, wakes: i64) -> bool {
        self.dm.left.store(wakes, Ordering::SeqCst);
        let at = self.sit(50_000).await;
        let first = live::first_scene(&self.cast).expect("a scene");
        tokio::select! {
            ended = at.table.run(first, None) => {
                assert_eq!(ended.expect("the run").stop, None);
                drop(at.table);
                at.writer.await.expect("the writer").expect("the record");
                at.seat.settled().await;
                false
            }
            () = self.dm.dead.notified() => {
                at.writer.abort();
                let _ = at.writer.await;
                true
            }
        }
    }

    /// Opens the story and dies before its first beat; gives how many answers wait for it. They
    /// wait for the next opening just the same.
    async fn dies_opening(&self) -> usize {
        let waiting = || {
            let save = Save::read(&self.dir).expect("the save");
            Past::read(&self.dir, &save).expect("the seat").unplayed()
        };
        if !self.dir.join(SAVE_JSON).exists() {
            return 0;
        }
        let before = waiting();
        let at = self.sit(50_000).await;
        at.writer.abort();
        drop(at.table);
        assert_eq!(waiting(), before);
        before.len()
    }

    /// The record's lines a reader compares: the engine's log, the page and the transcript.
    fn record(&self) -> [Vec<String>; 3] {
        ["session-log.jsonl", SEAT_WIRE_JSONL, "transcript.jsonl"].map(|name| {
            let text = std::fs::read_to_string(self.dir.join(name)).expect("the record");
            if name == SEAT_WIRE_JSONL {
                without_the_lost(&text)
            } else {
                text.lines().map(str::to_owned).collect()
            }
        })
    }
}

/// The seat's tape without the lines that say a moment was lost: a game nobody stopped has none.
fn without_the_lost(tape: &str) -> Vec<String> {
    let lost = words::Seat(Language::En).lost_beat();
    let (mut kept, mut gone) = (Vec::new(), 0);
    for line in tape.lines() {
        let mut line: Value = serde_json::from_str(line).expect("JSON");
        if line["event"]["text"] == lost {
            gone += 1;
            continue;
        }
        if let Some(seq) = line["seq"].as_u64() {
            line["seq"] = (seq - gone).into();
        }
        kept.push(line.to_string());
    }
    kept
}

impl Drop for Story {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

/// `value` with every list in order: a set comes back in another.
fn sorted(value: &Value) -> Value {
    match value {
        Value::Array(all) => {
            let mut all: Vec<Value> = all.iter().map(sorted).collect();
            all.sort_by_cached_key(Value::to_string);
            Value::Array(all)
        }
        Value::Object(all) => all.iter().map(|(k, v)| (k.clone(), sorted(v))).collect(),
        other => other.clone(),
    }
}

/// Plays `adventure` for `beats` at most, and at each writes the table down, puts another table
/// where it stands and writes that one down.
async fn kept_at_every_beat(adventure: &str, beats: u64) -> u64 {
    let story = Story::new(adventure, "beats");
    let at = story.sit(50_000).await;
    let first = live::first_scene(&story.cast).expect("a scene");
    at.table.begin(first, None).await.expect("it begins");
    let mut beat = 0;
    while beat < beats && !at.table.ended() {
        beat += 1;
        at.table.steps.store(beat, Ordering::SeqCst);
        at.table.step().await.expect("a beat");
        let save = at.table.kept().expect("a save");
        let written = serde_json::to_string(&save).expect("JSON");
        let read: Save = serde_json::from_str(&written).expect("it reads back");
        let empty = live::table_options(&story.cast, &at.engine, true, Language::En);
        let (game, _emits) = GameState::new(empty.expect("the table"));
        let other = TableLoop::new(LoopOptions::new(
            game,
            story.dm.clone(),
            story.players.clone(),
            None,
        ));
        other.take_back(read, Vec::new()).expect("it takes it back");
        let again = other.kept().expect("a save");
        let json = |save: &Save| sorted(&serde_json::to_value(save).expect("JSON"));
        assert_eq!(json(&again), json(&save), "beat {beat}");
    }
    beat
}

/// What the table holds between two beats is all in the save: written and read back, it is the
/// same at every beat of the Mill, and of the road to Wend with its cards, nights and pay.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_table_reads_back_the_same_at_every_beat() {
    let (mill, wend) = tokio::join!(
        kept_at_every_beat("the_silent_mill", 400),
        kept_at_every_beat("fair_in_wend", 60),
    );
    println!("{mill} beats of the Mill, {wend} of Wend");
    assert!(mill > 20 && wend > 20, "{mill} and {wend}");
}

/// The Mill, thrown away between beats and in the middle of them and opened again each time, ends
/// as the Mill nobody stopped: the same log and rolls, the same page, the same transcript. The
/// player is never asked twice for a move they had sent.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_story_opened_again_ends_as_if_nobody_left() {
    let whole = Story::new("the_silent_mill", "whole");
    assert_eq!(whole.play(50_000).await, None);
    let story = Story::new("the_silent_mill", "stopped");
    let (mut opened, mut answers) = (0, 0);
    for wakes in [2, 1, 3, 5, 1, 4].into_iter().cycle() {
        if !story.dies(wakes).await {
            break;
        }
        opened += 2;
        if answers < 2 {
            answers += story.dies_opening().await;
        }
        let beat = Save::read(&story.dir).map_or(0, |save| save.beat) + 2;
        if story.play(beat).await.is_none() {
            break;
        }
    }
    assert!(
        opened > 8 && answers > 0,
        "opened {opened} times, {answers} answers"
    );
    let tape = std::fs::read_to_string(story.dir.join(SEAT_WIRE_JSONL)).expect("the tape");
    let lost = words::Seat(Language::En).lost_beat();
    assert!(
        tape.contains(lost),
        "a moment the player read and lost is said"
    );
    let asked = |story: &Story| story.asked.load(Ordering::SeqCst);
    assert_eq!(asked(&story), asked(&whole), "nobody is asked twice");
    for (then, now) in whole.record().iter().zip(story.record()) {
        for (i, (then, now)) in then.iter().zip(&now).enumerate() {
            assert_eq!(now, then, "line {}", i + 1);
        }
        assert_eq!(now.len(), then.len());
    }
}

/// The scene saves of `adventure` played for `beats` at most, in order.
async fn every_scene_of(adventure: &str, beats: u64) -> Vec<SceneSave> {
    let mut story = Story::new(adventure, &format!("scenes-{beats}"));
    // The Mill's party lives through both fights.
    story.seed = 83;
    let at = story.sit(50_000).await;
    let first = live::first_scene(&story.cast).expect("a scene");
    at.table.begin(first, None).await.expect("it begins");
    let mut saves: Vec<SceneSave> = Vec::new();
    for beat in 1..=beats {
        if at.table.ended() {
            break;
        }
        at.table.steps.store(beat, Ordering::SeqCst);
        at.table.step().await.expect("a beat");
        at.table.keep().await.expect("the save");
        if story.dir.join(SCENE_SAVE_JSON).exists() {
            let save = story.scene_save();
            if saves.last().is_none_or(|last| last.scene != save.scene) {
                saves.push(save);
            }
        }
    }
    saves
}

/// What must be the same of a scene's start when its story opens there: all but the clocks.
fn of_the_story(save: &SceneSave) -> Value {
    let mut save = serde_json::to_value(save).expect("JSON");
    for scene in save["turns"]["scene_times"].as_array_mut().expect("scenes") {
        scene["started_at"].take();
        scene["ended_at"].take();
    }
    sorted(&save)
}

/// `adventure` opens at the start of the scene `save` is of: the same scene, party, flags and
/// story, on the same day of the same contract, and the living rested.
async fn opens_at(adventure: &str, save: &SceneSave) -> (Story, Table) {
    let story = Story::again(adventure, &save.scene, save);
    let checked = live::check_again(&story.cast, save).await;
    checked.expect("it opens");
    let at = story.sit(50_000).await;
    let first = live::first_scene(&story.cast).expect("a scene");
    at.table.begin(first, None).await.expect("it begins");
    let state = serde_json::to_value(at.table.dm_state().await.expect("the state"));
    for creature in state.expect("JSON")["creatures"].as_array().expect("some") {
        let is_one_of = |all: &[Handle]| all.iter().any(|h| creature["handle"] == h.0.as_str());
        if is_one_of(&save.dead) {
            assert_eq!(creature["life_state"], "dead", "{creature}");
        } else if is_one_of(&save.party) {
            assert_eq!(creature["hp"], creature["hp_max"], "{creature}");
        }
    }
    at.table.steps.store(1, Ordering::SeqCst);
    at.table.step().await.expect("a beat");
    let (now, then) = (of_the_story(&story.scene_save()), of_the_story(save));
    for (part, then) in then.as_object().expect("parts") {
        assert_eq!(&now[part], then, "{part} of {}", save.scene);
    }
    (story, at)
}

/// The Mill opens at the start of each of its scenes with one line to the player and none of what
/// brought the party there, and plays to its end.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_mill_opens_at_the_start_of_every_scene() {
    let saves = every_scene_of("the_silent_mill", 50_000).await;
    let scenes: Vec<&str> = saves.iter().map(|save| &save.scene[..]).collect();
    assert_eq!(saves.len(), 6, "{scenes:?}");
    let opened = saves.iter().map(|save| async move {
        let (story, at) = opens_at("the_silent_mill", save).await;
        let first = live::first_scene(&story.cast).expect("a scene");
        let report = at.table.run(first, None).await.expect("the run");
        assert_eq!(report.stop, None);
        let played = serde_json::to_value(&report.scenes).expect("JSON");
        let played = played.as_array().expect("scenes");
        assert!(played.starts_with(save.scenes["scenes"].as_array().expect("some")));
        drop(at.table);
        at.writer.await.expect("the writer").expect("the record");
        let [_, page, _] = story.record();
        let again = |line: &&String| line.contains("This scene starts again");
        assert_eq!(page.iter().filter(again).count(), 1);
        assert!(page[0].contains("This scene starts again"), "{}", page[0]);
    });
    futures_util::future::join_all(opened).await;
}

/// A story saved where the party had come back to a scene opens there as they left it (exit row
/// T2 of `docs/design/trust-the-narrator-design.md`): here on the green the Mill starts on, after
/// the road.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_story_opens_in_a_scene_the_party_came_back_to() {
    let mut save = every_scene_of("the_silent_mill", 60).await.swap_remove(1);
    let green = "s1_village_green";
    assert_ne!(save.scene, green);
    let reeve = |save: &mut SceneSave| {
        let left = save.left.iter_mut().find(|left| left.scene_id == green);
        let people = &mut left.expect("the green as left").creatures;
        people.retain(|c| c.placed.handle.0 != "osric_hale");
        people.len()
    };
    let stayed = reeve(&mut save);
    save.scene = green.into();
    let story = Story::again("the_silent_mill", "back", &save);
    let at = story.sit(50_000).await;
    let first = live::first_scene(&story.cast).expect("a scene");
    at.table.begin(first, None).await.expect("it begins");
    assert!(at.table.dm_tools.returned());
    let state = serde_json::to_value(at.table.dm_state().await.expect("the state"));
    let state = state.expect("JSON");
    let here = state["creatures"].as_array().expect("some");
    assert_eq!(here.len(), save.party.len() + stayed, "{here:?}");
    assert!(here.iter().all(|c| c["handle"] != "osric_hale"));
}

/// So does the road to Wend: the caravan stands where it stood, under the same contract.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_road_opens_at_the_start_of_its_scenes() {
    let saves = every_scene_of("fair_in_wend", 60).await;
    assert!(saves.len() > 1, "one scene is no road");
    for save in &saves {
        opens_at("fair_in_wend", save).await;
    }
}

/// A hero who died before the scene is dead when it starts again, their body where the party is,
/// and nobody is told of the death anew.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_dead_hero_stays_dead() {
    let mut save = fixture();
    save.dead = vec![save.party[1].clone()];
    let story = Story::again("the_silent_mill", "dead", &save);
    let at = story.sit(50_000).await;
    let first = live::first_scene(&story.cast).expect("a scene");
    at.table.begin(first, None).await.expect("it begins");
    at.table.steps.store(1, Ordering::SeqCst);
    at.table.step().await.expect("a beat");
    let again = at.table.scene_kept().await.expect("the engine");
    let again = again.expect("a save");
    assert_eq!((again.party, again.dead), (save.party, save.dead));
    at.table.delivered().await.expect("the page");
    let page = std::fs::read_to_string(story.dir.join(SEAT_WIRE_JSONL)).expect("the page");
    assert!(page.contains("A new place opens") || page.contains("Foes wait"));
    assert!(!page.contains(r#""kind":"life_state""#), "{page}");
}

/// The scene save written by an earlier build. When this can't be read any more, stories saved by
/// earlier builds can't either: raise `SCENE_FORMAT`, say so in the PR, and record the fixture
/// again with `NAT20_RECORD_SCENE_SAVE=1`.
fn fixture() -> SceneSave {
    serde_json::from_str(include_str!("../../tests/fixtures/scene-save.json"))
        .expect("this build reads the scene saves of the one before")
}

/// A story saved by an earlier build opens.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_earlier_builds_scene_save_opens() {
    if std::env::var_os("NAT20_RECORD_SCENE_SAVE").is_some() {
        let save = every_scene_of("the_silent_mill", 50_000)
            .await
            .swap_remove(4);
        let text = serde_json::to_string_pretty(&save).expect("JSON") + "\n";
        let file = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fixtures/scene-save.json"
        );
        std::fs::write(file, text).expect("the fixture");
        return;
    }
    let save = fixture();
    let story = Story::again("the_silent_mill", "earlier", &save);
    live::check_again(&story.cast, &save)
        .await
        .expect("it opens");
}
