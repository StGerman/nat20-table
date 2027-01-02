//! What the human's seat draws of the place (TS `loop.ts` `pickPlace`, `meet`, `placeNow`,
//! `mapChanged`): the scene's picture, painted plan and chapter page as it opens (AGT-159, MAP-39,
//! MAP-52), and the party's map (MAP-40), sent with the human's situation.

use std::collections::{BTreeSet, HashMap, HashSet};

use nat20_api_contract::{CommandResult, EventKind, Handle, State, WorldPosition};
use nat20_seat_contract::{SeatMap, SeatPlace};
use serde::{Deserialize, Serialize};
use serde_json::json;

use super::{TableLoop, WakeError};
use crate::pack::chapter::{ChapterFacts, chapter_drawing, chapter_place};
use crate::pack::pick::{facts_of, pick_picture, place_at, seat_place};
use crate::seat_map::{MapInput, same_map, seat_map_of};
use crate::transcript::RecordKind;

/// What the loop keeps of the place and the map it showed the seat.
#[derive(Default, Serialize, Deserialize)]
pub(super) struct PlaceBook {
    /// Each opened scene's place with its record and the picture picked, by scene id.
    shown: HashMap<String, SeatPlace>,
    /// The engine's names of the creatures the party has fought or seen yield, lower case.
    met: BTreeSet<String>,
    /// The map places a chapter page opened at so far.
    opened: BTreeSet<String>,
    /// The deeds this session wrote, from its own cursor on the log.
    deeds_written: Vec<String>,
    /// Each deed's seq in the log, for the map's told-through mark.
    deed_seqs: HashMap<String, i64>,
    /// The map last sent to the human's seat, and what it was built at.
    map_sent: Option<MapSent>,
    /// Whether a fight is running, so a creature spawned or placed into it is met too.
    fighting: bool,
}

#[derive(Serialize, Deserialize)]
struct MapSent {
    map: SeatMap,
    key: String,
    known: HashSet<String>,
    here: Option<String>,
}

impl TableLoop {
    fn places<R>(&self, f: impl FnOnce(&mut PlaceBook) -> R) -> R {
        self.st(|st| f(&mut st.places))
    }

    /// Picks the opened scene's picture from its place record and keeps it for the seat; the
    /// picture's `shows` line, for the Narrator's brief. The seat hears of the place just before
    /// its opening is told, never while a road card holds it.
    pub(super) async fn pick_place(&self, scene_id: &str) -> Result<Option<String>, WakeError> {
        let Some(scene) = self.pictures.get(scene_id) else {
            return Ok(None);
        };
        let r = self.request("dm", json!({"cmd": "get_state"})).await?;
        let state = match r.result {
            Some(CommandResult::GetState { state }) => Some(state),
            _ => None,
        };
        for e in self.new_events("dm", "place-deeds").await? {
            if let EventKind::DeedRemembered { deed, .. } = e.kind {
                self.places(|p| {
                    if !p.deeds_written.contains(&deed) {
                        p.deeds_written.push(deed);
                    }
                });
            }
        }
        let mut deeds = self.places(|p| p.deeds_written.clone());
        let (creatures, flags, world) = match &state {
            Some(State::Dm {
                creatures,
                flags,
                world,
                site_deeds,
                ..
            }) => {
                // What a site's world remembers from the sessions before counts as this
                // run's own deeds do (API-121).
                for d in site_deeds {
                    if !deeds.contains(&d.deed) {
                        deeds.push(d.deed.clone());
                    }
                }
                (creatures.as_slice(), flags.as_slice(), world.as_ref())
            }
            _ => (&[][..], &[][..], None),
        };
        let facts = facts_of(creatures, flags, world, &deeds, Some(scene));
        let picture = pick_picture(scene, &facts);
        let at = world.map(|w| &w.at);
        let drawing = self.chapter.as_ref().and_then(|book| {
            let place = chapter_place(book, scene.inside.as_deref(), at)?;
            self.places(|p| {
                let facts = ChapterFacts {
                    met: p.met.clone(),
                    deeds: facts.flags.clone(),
                    opened: p.opened.clone(),
                };
                chapter_drawing(book, &place, &facts)
            })
        });
        let place = seat_place(scene, picture, facts.hour, drawing);
        self.places(|p| {
            if let Some(inside) = &scene.inside {
                p.opened.insert(inside.clone());
            }
            p.shown.insert(scene_id.into(), place);
        });
        if let Some(picture) = picture {
            self.log(
                RecordKind::System,
                &format!("picture {} for {scene_id}", picture.art),
                "table",
                Default::default(),
            );
        }
        Ok(picture.map(|p| p.shows.clone()))
    }

    /// The creatures an event shows the party, to be met: a fight's participants, those who
    /// yield, and any creature spawned or placed while a fight runs (it joins the fight; TS met
    /// only the participants at its start, so a reinforcement's drawing never unlocked).
    pub(super) fn met_by(&self, kind: &EventKind) -> Vec<Handle> {
        self.places(|p| match kind {
            EventKind::CombatStarted { participants } => {
                p.fighting = true;
                participants.clone()
            }
            EventKind::CombatOver { .. } | EventKind::SceneLoaded { .. } => {
                p.fighting = false;
                Vec::new()
            }
            EventKind::Surrendered { handles } => handles.clone(),
            EventKind::Spawned { handles, .. } if p.fighting => handles.clone(),
            EventKind::CreaturePlaced { handle, .. } if p.fighting => vec![handle.clone()],
            _ => Vec::new(),
        })
    }

    /// The creatures the party fights or sees yield, by the engine's name, for the chapter
    /// drawing (MAP-52).
    pub(super) async fn meet(&self, handles: &[Handle]) -> Result<(), WakeError> {
        if self.chapter.is_none() {
            return Ok(());
        }
        let r = self.request("dm", json!({"cmd": "get_state"})).await?;
        if let Some(CommandResult::GetState {
            state: State::Dm { creatures, .. },
        }) = r.result
        {
            self.places(|p| {
                for c in creatures.iter().filter(|c| handles.contains(&c.handle)) {
                    p.met.insert(c.name.to_lowercase());
                }
            });
        }
        Ok(())
    }

    /// The scene's place as the seat sees it now: its hour and its painted plan follow the clock, so
    /// a watch passed in the same scene swaps the day plan for the night one (MAP-39). The picture stays
    /// the one picked as the scene opened.
    pub(super) fn place_now(&self, scene: &str, player: Option<&State>) -> Option<SeatPlace> {
        // A scene held behind a road card shows no place yet, not even its last visit's (AGT-100).
        if self.held(scene) {
            return None;
        }
        let place = self.places(|p| p.shown.get(scene).cloned())?;
        let watch = match player {
            Some(State::Player {
                world: Some(world), ..
            }) => world.clock.watch,
            _ => return Some(place),
        };
        let Some(pictures) = self.pictures.get(scene) else {
            return Some(place);
        };
        match place_at(&place, pictures, watch) {
            Some(now) => {
                self.places(|p| p.shown.insert(scene.into(), now.clone()));
                Some(now)
            }
            None => Some(place),
        }
    }

    fn held(&self, scene: &str) -> bool {
        self.st(|st| st.open_later.as_ref().is_some_and(|o| o.scene_id == scene))
    }

    /// The party's map for the human's seat (MAP-40, design §5.2), when it differs from the one
    /// last sent: built at the table's told-through mark, so a company line waits for the
    /// narration that tells its deed. A deed remembered before this session counts as told.
    pub(super) async fn map_changed(
        &self,
        player: Option<&State>,
        scene: &str,
    ) -> Result<Option<SeatMap>, WakeError> {
        let (Some(source), Some(State::Player { world, .. })) = (&self.map, player) else {
            return Ok(None);
        };
        let told = self.table(|s| s.narrated_to_human);
        let at = world.as_ref().map(|w| &w.at);
        let at_place = match at {
            Some(WorldPosition::At { place }) => Some(place.clone()),
            _ => None,
        };
        let scene_in = self.pictures.get(scene).and_then(|p| p.inside.clone());
        // A scene held behind a road card is not reached yet (AGT-100): the mark stays where the
        // last opening left it, and the place the party arrived at waits for its own opening.
        let held = self.held(scene);
        let arriving: Vec<Option<String>> = if held {
            vec![scene_in.clone(), at_place.clone()]
        } else {
            vec![]
        };
        let (before, here_before, shown) = self.places(|p| {
            (
                p.map_sent
                    .as_ref()
                    .map(|m| m.known.clone())
                    .unwrap_or_default(),
                p.map_sent.as_ref().and_then(|m| m.here.clone()),
                p.shown.keys().cloned().collect::<Vec<_>>(),
            )
        });
        let candidates = world
            .iter()
            .flat_map(|w| w.places.iter().map(|p| p.id.clone()))
            .chain(
                shown
                    .iter()
                    .filter_map(|s| self.pictures.get(s).and_then(|p| p.inside.clone())),
            );
        let known: HashSet<String> = candidates
            .filter(|p| before.contains(p) || !arriving.contains(&Some(p.clone())))
            .collect();
        let here = if held {
            here_before
        } else {
            scene_in.or(at_place)
        };
        let mut sorted: Vec<&String> = known.iter().collect();
        sorted.sort();
        let key = format!(
            "{told}|{}|{}",
            sorted
                .iter()
                .map(|s| s.as_str())
                .collect::<Vec<_>>()
                .join(","),
            here.as_deref().unwrap_or("")
        );
        if self.places(|p| p.map_sent.as_ref().is_some_and(|m| m.key == key)) {
            return Ok(None);
        }
        let r = self.request("dm", json!({"cmd": "get_state"})).await?;
        let notes = match r.result {
            Some(CommandResult::GetState {
                state: State::Dm { notes, .. },
            }) => notes,
            _ => Vec::new(),
        };
        for e in self.new_events("dm", "map-deeds").await? {
            if let EventKind::DeedRemembered { deed, .. } = &e.kind {
                let seq = super::seq(&e);
                self.places(|p| {
                    p.deed_seqs.entry(deed.clone()).or_insert(seq);
                });
            }
        }
        let language = self.language();
        Ok(self.places(|p| {
            let seqs = &p.deed_seqs;
            let told_fn = |deed: &str| seqs.get(deed).copied().unwrap_or(-1) <= told;
            let input = MapInput {
                source,
                language,
                notes: &notes,
                told: &told_fn,
                known: &known,
                here: here.as_deref(),
            };
            let last = p.map_sent.as_ref().map(|m| &m.map);
            let map = seat_map_of(&input, last);
            let changed = !same_map(last, &map);
            p.map_sent = Some(MapSent {
                map: map.clone(),
                key,
                known: known.clone(),
                here: here.clone(),
            });
            changed.then_some(map)
        }))
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex, PoisonError};

    use futures_util::future::BoxFuture;
    use indexmap::IndexMap;
    use nat20_api_contract::{CommandResult, Handle};
    use nat20_seat_contract::{
        Language, SeatDaylight, SeatFocus, SeatHour, SeatPicture, SeatPlace, SeatPlanArt,
        SeatPlanFrame, TableEvent,
    };

    use crate::agents::{DmAgent, Seat, WakeResult};
    use crate::briefing::{BriefingLine, render};
    use crate::engine::GameEngine;
    use crate::pack::pick::{PlacePicture, PlacePlan, ScenePictures};
    use crate::pack::place::{Focus, Frame, Theme, Time};
    use crate::scripted::{ScriptedSeat, SeatPolicy, TrailDm};
    use crate::seat_lines::SeatNames;
    use crate::state::{GameState, TableOptions, write_out};
    use crate::table_loop::{LoopOptions, TableLoop};
    use crate::tools::DmTools;
    use crate::transcript::DmWake;

    /// The trail Narrator, keeping each scene opening's briefing.
    #[derive(Default)]
    struct Heard {
        dm: TrailDm,
        openings: Mutex<Vec<String>>,
        first: First,
    }

    /// What the Narrator does with its first opening.
    #[derive(Clone, Copy, Default, PartialEq)]
    enum First {
        #[default]
        Tells,
        LetsItGoBy,
        /// Goes on to the yard without a word.
        WalksOn,
    }

    impl DmAgent for Heard {
        fn wake<'a>(
            &'a self,
            wake: DmWake,
            briefing: &'a [BriefingLine],
            tools: &'a Arc<DmTools>,
        ) -> BoxFuture<'a, WakeResult> {
            if wake == DmWake::SceneOpen {
                let mut openings = self.openings.lock().unwrap_or_else(PoisonError::into_inner);
                openings.push(render(briefing));
                if self.first != First::Tells && openings.len() == 1 {
                    let on = self.first == First::WalksOn;
                    return Box::pin(async move {
                        if on {
                            let went = tools
                                .load_scene("m3_s3_yard", Some(&["bren".to_string()]))
                                .await?;
                            assert!(went.ok, "{}", went.text);
                        }
                        Ok(None)
                    });
                }
            }
            self.dm.wake(wake, briefing, tools)
        }
    }

    fn scene(id: &str, name: &str, look: &str) -> ScenePictures {
        ScenePictures {
            id: id.into(),
            inside: None,
            world: "wend".into(),
            name: name.into(),
            look: look.into(),
            pictures: vec![],
            plans: vec![],
            model: None,
            hour: None,
            people: IndexMap::new(),
            anchors: IndexMap::new(),
        }
    }

    /// The mill's yard: a night picture, one for a flag never set, a day picture, and its plans.
    fn yard_with_pictures() -> ScenePictures {
        let focus = Focus { x: 0.4, y: 0.6 };
        let frame = Frame {
            west_ft: -50.0,
            east_ft: 50.0,
            south_ft: -20.0,
            north_ft: 60.0,
        };
        let picture = |art: &str, time, when: Option<&str>, shows: &str| PlacePicture {
            art: art.into(),
            time,
            when: when.map(Into::into),
            people: vec![],
            shows: shows.into(),
            focus,
        };
        let plan = |art: &str, time, theme| PlacePlan {
            art: art.into(),
            time,
            theme,
            frame_ft: frame,
        };
        let mut yard = scene("yard", "The yard", "A cobbled yard.");
        yard.pictures = vec![
            picture(
                "places/wend/yard-night.jpg",
                Time::Night,
                None,
                "The yard by night.",
            ),
            picture(
                "places/wend/yard-flag.jpg",
                Time::Any,
                Some("never_set"),
                "A flag.",
            ),
            picture(
                "places/wend/yard.jpg",
                Time::Day,
                None,
                "A wolf by the kennel.",
            ),
        ];
        yard.plans = vec![
            plan("plans/wend/yard-night.jpg", Time::Night, Theme::Light),
            plan("plans/wend/yard-day-dark.jpg", Time::Day, Theme::Dark),
            plan("plans/wend/yard-day.jpg", Time::Day, Theme::Light),
        ];
        yard
    }

    /// TS `loop.test.ts` "the window is told a scene's place once it opens, with the picture
    /// the table picked, and the Narrator what it shows (CON-26, AGT-159)".
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn the_window_is_told_a_scenes_place_and_the_narrator_what_it_shows() {
        let yard = yard_with_pictures();
        let pictures = IndexMap::from([
            (
                "m3_s1_green".to_string(),
                scene("green", "The green", "Grass."),
            ),
            ("m3_s3_yard".to_string(), yard),
        ]);
        let (places, openings, opened_at) = play(pictures, First::Tells).await;
        // Each place is named before its opening is told, so the page turns under the last words
        // told on the way and not above them (Stas's phone run of 2026-12-23).
        assert_eq!(
            opened_at,
            [Some("The green"), None, Some("The yard"), None, None].map(|n| n.map(String::from))
        );
        // In the order played: the green, the road with no place, the yard, and none after it.
        let mut order: Vec<Option<SeatPlace>> = Vec::new();
        for place in places {
            if order.last() != Some(&place) || order.is_empty() {
                order.push(place);
            }
        }
        let green = SeatPlace {
            name: "The green".into(),
            plate: "wend/green".into(),
            plan: "wend/green".into(),
            id: Some("green".into()),
            look: Some("Grass.".into()),
            picture: None,
            plan_art: None,
            plan_frame_ft: None,
            drawing: None,
            daylight: Some(SeatDaylight::Day),
            hour: Some(SeatHour::Day),
            model: None,
        };
        let yard = SeatPlace {
            name: "The yard".into(),
            plate: "wend/yard.jpg".into(),
            plan: "wend/yard".into(),
            id: Some("yard".into()),
            look: Some("A cobbled yard.".into()),
            picture: Some(SeatPicture {
                art: "places/wend/yard.jpg".into(),
                focus: SeatFocus { x: 0.4, y: 0.6 },
                shows: "A wolf by the kennel.".into(),
            }),
            plan_art: Some(SeatPlanArt {
                light: "plans/wend/yard-day.jpg".into(),
                dark: Some("plans/wend/yard-day-dark.jpg".into()),
            }),
            plan_frame_ft: Some(SeatPlanFrame {
                west_ft: -50.0,
                east_ft: 50.0,
                south_ft: -20.0,
                north_ft: 60.0,
            }),
            drawing: None,
            daylight: Some(SeatDaylight::Day),
            hour: Some(SeatHour::Day),
            model: None,
        };
        assert_eq!(order, vec![Some(green), None, Some(yard), None]);
        let told = openings
            .iter()
            .filter(|b| b.contains("It shows, as fact: \"A wolf by the kennel.\""))
            .count();
        assert_eq!(
            told, 1,
            "the yard's opening, and no other, is told what the picture shows"
        );
        let (plain, ..) = play(IndexMap::new(), First::Tells).await;
        assert!(
            plain.iter().all(Option::is_none),
            "a table with no places tells none"
        );
    }

    /// AGT-212: an opening the Narrator let go by without a word is asked for once more, so the
    /// player sees where they are.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn an_opening_with_no_word_is_asked_for_again() {
        let (_, plain, told) = play(IndexMap::new(), First::Tells).await;
        let (_, asked, told_again) = play(IndexMap::new(), First::LetsItGoBy).await;
        assert_eq!(asked.len(), plain.len() + 1);
        assert!(asked[1].contains("Open it for the table"), "{}", asked[1]);
        assert_eq!(told_again.len(), told.len(), "an opening was never told");

        // One that went on to another scene has left the first, and opens the next once.
        let (_, asked, _) = play(IndexMap::new(), First::WalksOn).await;
        let of = |scene: &str| asked.iter().filter(|b| b.contains(scene)).count();
        assert_eq!([of("Scene m3_s1_green"), of("Scene m3_s3_yard")], [1, 1]);
    }

    /// The Silent Mill at its site, with a phone's art: the green opens on Wendford's chapter
    /// drawing, and the human's map comes with the first situation and not again until it changes.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn the_mill_opens_on_its_chapter_page_and_sends_the_map_once() {
        let dir = crate::pack::studio().join("scenarios/the_silent_mill");
        let pack = crate::pack::read::read_pack(&dir).expect("the pack");
        let adventure = &pack.adventure;
        let site = adventure
            .site
            .as_ref()
            .map(serde_json::to_value)
            .transpose()
            .expect("the site");
        let engine = Arc::new(
            GameEngine::start_at_site("table", &dir, Some(1), site, None)
                .await
                .expect("the engine"),
        );
        let mut options = TableOptions::new(engine, Some(Handle("bren".into())), vec![]);
        options.seated = true;
        let (game, emits) = GameState::new(options);
        let seat = Arc::new(ScriptedSeat::new("bren", vec![], SeatPolicy::Pass, &[]));
        let _writer = tokio::spawn(write_out(emits, None, None, None));
        let mut lo = LoopOptions::new(
            game,
            Arc::new(Heard::default()),
            vec![],
            Some(seat as Arc<dyn Seat>),
        );
        lo.pictures =
            crate::pack::pick::read_scene_pictures(&dir, adventure, false).expect("pictures");
        lo.map = crate::seat_map::pack_map(&dir, adventure).expect("the map");
        lo.chapter = crate::pack::chapter::pack_chapter(&dir, adventure).expect("the book");
        assert!(lo.map.is_some() && lo.chapter.is_some());
        let table = TableLoop::new(lo);
        let scene = "s1_village_green";
        table
            .request(
                "dm",
                serde_json::json!({"cmd": "load_scene", "scene_id": scene}),
            )
            .await
            .expect("the scene");
        table.pick_place(scene).await.expect("the pick");
        let state = table.human_state().await.expect("the state");
        let place = table.place_now(scene, state.as_ref()).expect("the place");
        assert_eq!(place.id.as_deref(), Some("wendford_green"));
        let drawing = place.drawing.expect("a chapter page");
        assert_eq!(drawing.light, "chapter/wend/light/wendford_well.webp");
        let map = table
            .map_changed(state.as_ref(), scene)
            .await
            .expect("the map")
            .expect("the first situation carries the map");
        assert!(
            map.sheets.iter().any(|s| s.mark.is_some()),
            "the party's mark"
        );
        assert_eq!(
            table
                .map_changed(state.as_ref(), scene)
                .await
                .expect("the map"),
            None,
            "an unchanged map is not sent again"
        );
    }

    /// The Mill's yard at a Russian seat: the panel names the wolves and goblins and the party in
    /// Russian, over the engine's English names (Stas's phone run of 2026-12-23 showed "Goblin
    /// Warrior" and "Torva"); an English seat gets no names of its own.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_russian_seat_names_the_creatures_in_russian() {
        let dir = crate::pack::studio().join("scenarios/the_silent_mill");
        let engine = Arc::new(
            GameEngine::start("table", &dir, Some(1))
                .await
                .expect("the engine"),
        );
        let mut options = TableOptions::new(engine, Some(Handle("bren".into())), vec![]);
        options.seated = true;
        let (game, _emits) = GameState::new(options);
        let seat = Arc::new(ScriptedSeat::new("bren", vec![], SeatPolicy::Pass, &[]));
        let table = TableLoop::new(LoopOptions::new(
            game,
            Arc::new(Heard::default()),
            vec![],
            Some(seat as Arc<dyn Seat>),
        ));
        for load in [
            serde_json::json!({"cmd": "load_scene", "scene_id": "s1_village_green"}),
            serde_json::json!({"cmd": "load_scene", "scene_id": "s3_mill_yard", "party": ["bren", "torva"]}),
        ] {
            let r = table.request("dm", load).await.expect("the scene");
            assert!(r.result.is_some(), "{r:?}");
        }
        let seen = table
            .request("bren", serde_json::json!({"cmd": "get_state"}))
            .await
            .expect("the state");
        let Some(CommandResult::GetState { state }) = seen.result else {
            panic!("{seen:?}");
        };
        let shown = |language| {
            let ru = IndexMap::from([("torva".to_string(), "Торва".to_string())]);
            let names = SeatNames::new(language, ru, Default::default());
            crate::situation::situation_of(&state, None, None, &names, &Default::default())
                .expect("a situation")
                .shown
        };
        assert_eq!(shown(Language::En), None);
        let ru = shown(Language::Ru).expect("the names");
        assert_eq!(ru.get("torva").map(String::as_str), Some("Торва"));
        let foes: Vec<&String> = ru
            .iter()
            .filter(|(h, _)| h.starts_with("goblin") || h.starts_with("wolf"))
            .map(|(_, name)| name)
            .collect();
        assert_eq!(foes.len(), 7);
        assert!(
            foes.iter()
                .all(|n| n.starts_with("Гоблин") || n.starts_with("Волк")),
            "{foes:?}"
        );
    }

    /// The trail from the green with no AI players and the human fighting by rule: the place of
    /// each situation the seat was shown, the Narrator's scene opening briefings, and the place the
    /// seat had last heard of as each opening was told.
    async fn play(
        pictures: IndexMap<String, ScenePictures>,
        first: First,
    ) -> (Vec<Option<SeatPlace>>, Vec<String>, Vec<Option<String>>) {
        let data = crate::pack::repo().join("crates/nat20-api-server/data");
        let engine = Arc::new(
            GameEngine::start("table", &data, Some(5))
                .await
                .expect("the engine"),
        );
        let mut options = TableOptions::new(engine, Some(Handle("bren".into())), vec![]);
        options.seated = true;
        let (game, emits) = GameState::new(options);
        let seat = Arc::new(ScriptedSeat::new("bren", vec![], SeatPolicy::Fight, &[]));
        let writer = tokio::spawn(write_out(
            emits,
            None,
            None,
            Some(seat.clone() as Arc<dyn Seat>),
        ));
        let dm = Arc::new(Heard {
            first,
            ..Heard::default()
        });
        let mut lo = LoopOptions::new(
            game,
            dm.clone(),
            vec![],
            Some(seat.clone() as Arc<dyn Seat>),
        );
        lo.situation = true;
        lo.max_steps = 400;
        lo.pictures = pictures;
        let table = TableLoop::new(lo);
        table.run("m3_s1_green", None).await.expect("the run");
        drop(table);
        let _ = tokio::time::timeout(std::time::Duration::from_secs(10), writer).await;
        let shown = seat.shown();
        let mut named = None;
        let mut opened_at = Vec::new();
        for e in &shown {
            match e {
                TableEvent::Situation { place, .. } => {
                    named = place.as_ref().map(|p| p.name.clone());
                }
                TableEvent::Narration { text, .. } if text == "A new place opens before you." => {
                    opened_at.push(named.clone());
                }
                _ => {}
            }
        }
        let places = shown
            .into_iter()
            .filter_map(|e| match e {
                TableEvent::Situation { place, .. } => Some(place.map(|p| *p)),
                _ => None,
            })
            .collect();
        let openings = dm
            .openings
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        (places, openings, opened_at)
    }

    /// A creature spawned or placed while a fight runs joins it and is met; out of a fight it is
    /// not, and a fight's end or a new scene closes the window.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_creature_joining_a_running_fight_is_met() {
        use nat20_api_contract::{CombatOverReason, EventKind, Mode};
        let data = crate::pack::repo().join("crates/nat20-api-server/data");
        let engine = Arc::new(
            GameEngine::start("table", &data, Some(5))
                .await
                .expect("the engine"),
        );
        let (game, _emits) = GameState::new(TableOptions::new(engine, None, vec![]));
        let table = TableLoop::new(LoopOptions::new(
            game,
            Arc::new(Heard::default()),
            vec![],
            None,
        ));
        let h = |s: &str| Handle(s.into());
        let rat = || EventKind::Spawned {
            spawn_id: "rats".into(),
            handles: vec![h("rat_1")],
        };
        let placed = || EventKind::CreaturePlaced {
            handle: h("wolf_3"),
            monster: "wolf".into(),
        };
        assert!(table.met_by(&rat()).is_empty(), "no fight yet");
        let started = EventKind::CombatStarted {
            participants: vec![h("bren"), h("gritch")],
        };
        assert_eq!(table.met_by(&started), vec![h("bren"), h("gritch")]);
        assert_eq!(table.met_by(&rat()), vec![h("rat_1")]);
        assert_eq!(table.met_by(&placed()), vec![h("wolf_3")]);
        let over = EventKind::CombatOver {
            winner: None,
            reason: CombatOverReason::Fled,
        };
        assert!(table.met_by(&over).is_empty());
        assert!(table.met_by(&placed()).is_empty(), "the fight is over");
        table.met_by(&started);
        let loaded = EventKind::SceneLoaded {
            scene_id: "s5".into(),
            mode: Mode::Explore,
        };
        table.met_by(&loaded);
        assert!(
            table.met_by(&rat()).is_empty(),
            "a new scene ends the fight"
        );
        let yielded = EventKind::Surrendered {
            handles: vec![h("goblin_2")],
        };
        assert_eq!(table.met_by(&yielded), vec![h("goblin_2")]);
    }
}
