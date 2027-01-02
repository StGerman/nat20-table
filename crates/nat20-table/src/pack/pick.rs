//! The picture and plan of a scene's place (TS `game/src/pack/place-pick.ts`; AGT-159, registries
//! design §5.1, CON-30): the first of its record's pictures whose time fits, whose flag the party
//! holds and whose people all stand in the scene; none, and the window draws a title page. A pure
//! function of the record and the party's facts, so a test with no model holds it.

use std::{collections::BTreeSet, path::Path};

use indexmap::IndexMap;
use nat20_api_contract::{Bond, CreatureFull, InPlainSight, Side, Watch, WorldDm};
use nat20_seat_contract::{
    SeatDaylight, SeatFocus, SeatHour, SeatModel, SeatPicture, SeatPlace, SeatPlanArt,
};
use serde::Serialize;

use super::{
    adventure::Adventure,
    json::Json,
    model::{Skins, read_skins},
    place::{AnchorKind, Focus, Frame, PlaceRecord, Theme, Time},
    places::read_place_records,
    read::pack_world,
    read_json,
};

/// One picture of a place, as the table picks it; `art` is the path the seat fetches it by.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PlacePicture {
    /// Its art path.
    pub art: String,
    /// When it holds.
    pub time: Time,
    /// The flag the party must hold.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub when: Option<String>,
    /// The people it draws.
    pub people: Vec<String>,
    /// What it shows, in the run's language.
    pub shows: String,
    /// Where the eye goes.
    pub focus: Focus,
}

/// One painted plan of a place; `art` is the path the seat fetches it by.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PlacePlan {
    /// Its art path.
    pub art: String,
    /// Day or night.
    pub time: Time,
    /// Light or dark sheet.
    pub theme: Theme,
    /// The ground it covers.
    pub frame_ft: Frame,
}

/// A scene's place with its pictures in pick order, and which creature is which person.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ScenePictures {
    /// The place's id.
    pub id: String,
    /// The map place it lies in; none for a stretch of road.
    #[serde(rename = "in", skip_serializing_if = "Option::is_none")]
    pub inside: Option<String>,
    /// The world's folder name.
    pub world: String,
    /// Its name in the run's language.
    pub name: String,
    /// Its look in the run's language.
    pub look: String,
    /// Its pictures, in pick order.
    pub pictures: Vec<PlacePicture>,
    /// Its plans.
    pub plans: Vec<PlacePlan>,
    /// The place as a model, when it has one (CON-159).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<SeatModel>,
    /// The hour the scene states, for a run with no world clock.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hour: Option<SeatHour>,
    /// Creature handle to person id, from the scene file and its spawns.
    pub people: IndexMap<String, String>,
    /// What kind of thing each of its anchors is, by anchor id (CON-111).
    pub anchors: IndexMap<String, AnchorKind>,
}

/// What the party's state says, for a pick.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PickFacts {
    /// The hour.
    pub hour: SeatHour,
    /// The flags and deeds the party holds.
    pub flags: Vec<String>,
    /// The handles of the creatures in the loaded scene.
    pub present: Vec<String>,
    /// The world's people the run has there, alive, by person id.
    pub people: Vec<String>,
}

/// The hour a place is drawn in: the living world's watch, else what the scene states, else day.
pub fn hour_of(watch: Option<Watch>, stated: Option<SeatHour>) -> SeatHour {
    match watch {
        Some(Watch::Dawn) => SeatHour::Morning,
        Some(Watch::Morning | Watch::Afternoon) => SeatHour::Day,
        Some(Watch::Evening) => SeatHour::Evening,
        Some(Watch::Night | Watch::SmallHours) => SeatHour::Night,
        None => stated.unwrap_or(SeatHour::Day),
    }
}

/// Day or night at an hour: the morning and the evening are day.
pub fn daylight_of(hour: SeatHour) -> SeatDaylight {
    match hour {
        SeatHour::Night => SeatDaylight::Night,
        SeatHour::Morning | SeatHour::Day | SeatHour::Evening => SeatDaylight::Day,
    }
}

/// The art of a plan: the light sheet, and the dark one where drawn.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PlanArt {
    /// The light sheet.
    pub light: String,
    /// The dark sheet.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dark: Option<String>,
}

/// The painted plans for this time of day, with the ground they cover; none when the place has
/// no light plan for it (there are no night-dark plans: the app dims the light one).
pub fn plans_for(scene: &ScenePictures, daylight: SeatDaylight) -> Option<(PlanArt, Frame)> {
    let time = match daylight {
        SeatDaylight::Day => Time::Day,
        SeatDaylight::Night => Time::Night,
    };
    let of = |theme| {
        scene
            .plans
            .iter()
            .find(|p| p.time == time && p.theme == theme)
    };
    let light = of(Theme::Light)?;
    let art = PlanArt {
        light: light.art.clone(),
        dark: of(Theme::Dark).map(|p| p.art.clone()),
    };
    Some((art, light.frame_ft))
}

/// Held while somebody in the scene who is not of the party is tied with a rope, by the engine's
/// record (design `what-never-worked-design.md`, rule C1): a picture that shows a knot waits on
/// it, so it never shows one nobody tied.
pub const CAPTIVE_ROPED: &str = "captive_roped";

/// The pick's facts from the DM's view of the loaded scene (TS `factsOf`): a picture's `when` is
/// held when it is a session flag or a deed, one the campaign's world remembers or one this
/// session wrote (`deeds`: a site session has no world in `get_state`); the creatures in the
/// scene; the world's people who live in the place the scene lies in and the open card's cast,
/// alive; the hour from the clock, or from the scene where no clock runs.
pub fn facts_of(
    creatures: &[CreatureFull],
    flags: &[String],
    world: Option<&WorldDm>,
    deeds: &[String],
    scene: Option<&ScenePictures>,
) -> PickFacts {
    let place_in = scene.and_then(|s| s.inside.as_deref());
    let npcs = world.map(|w| w.npcs.as_slice()).unwrap_or_default();
    let alive = |id: &str| npcs.iter().any(|n| n.alive && n.id == id);
    let residents = npcs
        .iter()
        .filter(|n| n.alive && place_in.is_some() && n.place.as_deref() == place_in)
        .map(|n| n.id.clone());
    let cast = world
        .and_then(|w| w.card.as_ref())
        .map(|c| {
            c.cast
                .iter()
                .filter(|id| alive(id))
                .cloned()
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let mut people: Vec<String> = Vec::new();
    for id in residents.chain(cast) {
        if !people.contains(&id) {
            people.push(id);
        }
    }
    let mut held: Vec<String> = Vec::new();
    let world_deeds = world
        .into_iter()
        .flat_map(|w| w.deeds.iter().map(|d| &d.deed));
    for flag in flags.iter().chain(world_deeds).chain(deeds) {
        if !held.contains(flag) {
            held.push(flag.clone());
        }
    }
    let tied = |c: &CreatureFull| {
        c.side != Side::Party
            && c.in_plain_sight.iter().any(|s| {
                matches!(
                    s,
                    InPlainSight::Bound {
                        with: Bond::Rope,
                        ..
                    }
                )
            })
    };
    if creatures.iter().any(tied) {
        held.push(CAPTIVE_ROPED.into());
    }
    PickFacts {
        hour: hour_of(world.map(|w| w.clock.watch), scene.and_then(|s| s.hour)),
        flags: held,
        present: creatures.iter().map(|c| c.handle.0.clone()).collect(),
        people,
    }
}

/// The seat's place for a scene as it opens (TS `pickPlace`'s object): the picture picked, the
/// plan for the time of day and the chapter page's drawing.
pub fn seat_place(
    scene: &ScenePictures,
    picture: Option<&PlacePicture>,
    hour: SeatHour,
    drawing: Option<super::chapter::ChapterDrawing>,
) -> SeatPlace {
    let mut place = SeatPlace {
        name: scene.name.clone(),
        plate: match picture {
            Some(p) => p.art.strip_prefix("places/").unwrap_or(&p.art).to_string(),
            None => format!("{}/{}", scene.world, scene.id),
        },
        plan: format!("{}/{}", scene.world, scene.id),
        id: Some(scene.id.clone()),
        look: Some(scene.look.clone()),
        picture: picture.map(|p| SeatPicture {
            art: p.art.clone(),
            focus: SeatFocus {
                x: p.focus.x,
                y: p.focus.y,
            },
            shows: p.shows.clone(),
        }),
        plan_art: None,
        plan_frame_ft: None,
        drawing: drawing.map(|d| nat20_seat_contract::SeatThemed {
            light: d.light,
            dark: d.dark,
        }),
        daylight: None,
        hour: None,
        model: scene.model.clone(),
    };
    set_time(&mut place, scene, hour);
    place
}

/// What of the place follows the clock: the hour, day or night, and the plan painted for it.
fn set_time(place: &mut SeatPlace, scene: &ScenePictures, hour: SeatHour) {
    let daylight = daylight_of(hour);
    let plan = plans_for(scene, daylight);
    place.hour = Some(hour);
    place.daylight = Some(daylight);
    place.plan_art = plan.as_ref().map(|(art, _)| SeatPlanArt {
        light: art.light.clone(),
        dark: art.dark.clone(),
    });
    place.plan_frame_ft = plan.map(|(_, f)| f.into());
}

/// The seat's place at this watch (TS `planAt`, MAP-39): its hour and its painted plan follow the
/// clock within a scene, the picture stays the one picked as it opened. `None` when nothing
/// changed.
pub fn place_at(place: &SeatPlace, scene: &ScenePictures, watch: Watch) -> Option<SeatPlace> {
    let mut now = place.clone();
    set_time(&mut now, scene, hour_of(Some(watch), None));
    (now != *place).then_some(now)
}

/// The first picture that fits, or none. A world person placed in the scene stands under their
/// own id as handle; a pack's person by the scene file's `npc`.
pub fn pick_picture<'a>(scene: &'a ScenePictures, facts: &PickFacts) -> Option<&'a PlacePicture> {
    let daylight = daylight_of(facts.hour);
    let here: BTreeSet<&str> = facts
        .present
        .iter()
        .map(|h| scene.people.get(h).unwrap_or(h).as_str())
        .chain(facts.people.iter().map(String::as_str))
        .collect();
    scene.pictures.iter().find(|p| {
        let time = matches!(
            (p.time, daylight),
            (Time::Any, _) | (Time::Day, SeatDaylight::Day) | (Time::Night, SeatDaylight::Night)
        );
        time && p.when.as_ref().is_none_or(|w| facts.flags.contains(w))
            && p.people.iter().all(|who| here.contains(who.as_str()))
    })
}

/// Each scene's place pictures, by scene id in play order, in Russian or English: for every scene
/// that names a place of the pack's world. None for a pack in no world; an error for a scene
/// file that is there but not JSON, as the TS `JSON.parse` throws.
pub fn read_scene_pictures(
    dir: &Path,
    adventure: &Adventure,
    russian: bool,
) -> Result<IndexMap<String, ScenePictures>, String> {
    let Some(world) = pack_world(dir, adventure) else {
        return Ok(IndexMap::new());
    };
    let (places, _) = read_place_records(&world);
    let (skins, _) = read_skins(&world);
    let name = world
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    adventure
        .scenes
        .iter()
        .filter_map(|scene| {
            let place = places.get(scene.place.as_ref()?)?;
            let shown = people_of(dir, &scene.id).map(|people| {
                let pictures = ScenePictures {
                    hour: scene.hour,
                    people,
                    ..shown_of(place, &name, russian, &skins)
                };
                (scene.id.clone(), pictures)
            });
            Some(shown)
        })
        .collect()
}

/// What a place's record gives every scene that plays there.
fn shown_of(place: &PlaceRecord, world: &str, russian: bool, skins: &Skins) -> ScenePictures {
    let pick = |en: &String, ru: &String| if russian { ru.clone() } else { en.clone() };
    ScenePictures {
        id: place.id.clone(),
        inside: place.inside.clone(),
        world: world.into(),
        name: pick(&place.name, &place.name_ru),
        look: pick(&place.look, &place.look_ru),
        pictures: place
            .pictures
            .iter()
            .map(|p| PlacePicture {
                art: format!("places/{world}/{}", p.file),
                time: p.time,
                when: p.when.clone(),
                people: p.people.clone(),
                shows: pick(&p.shows, &p.shows_ru),
                focus: p.focus,
            })
            .collect(),
        plans: place
            .plans
            .iter()
            .map(|p| PlacePlan {
                art: format!("plans/{world}/{}", p.file),
                time: p.time,
                theme: p.theme,
                frame_ft: p.frame_ft,
            })
            .collect(),
        model: place
            .model
            .as_ref()
            .map(|m| m.seat(world, &place.anchors, skins)),
        hour: None,
        people: IndexMap::new(),
        anchors: place
            .anchors
            .iter()
            .map(|a| (a.id.clone(), a.kind))
            .collect(),
    }
}

/// The scene file's creatures and spawned creatures that are people, handle to person id; none
/// when the scene has no file.
fn people_of(dir: &Path, scene: &str) -> Result<IndexMap<String, String>, String> {
    let path = dir.join("scenes").join(format!("{scene}.json"));
    if !path.exists() {
        return Ok(IndexMap::new());
    }
    let file: Json = read_json(&path)?;
    fn list(value: Option<&Json>) -> &[Json] {
        match value {
            Some(Json::Array(items)) => items,
            _ => &[],
        }
    }
    let spawned = list(file.get("spawns"))
        .iter()
        .flat_map(|s| list(s.get("creatures")));
    Ok(list(file.get("creatures"))
        .iter()
        .chain(spawned)
        .filter_map(|c| {
            let handle = c.get("handle")?.as_str()?;
            let npc = c.get("npc")?.as_str()?;
            Some((handle.to_string(), npc.to_string()))
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plan(art: &str, time: Time, theme: Theme, west_ft: f64) -> PlacePlan {
        PlacePlan {
            art: art.into(),
            time,
            theme,
            frame_ft: Frame {
                west_ft,
                east_ft: 60.0,
                south_ft: 0.0,
                north_ft: 40.0,
            },
        }
    }

    fn yard(plans: Vec<PlacePlan>) -> ScenePictures {
        ScenePictures {
            id: "s3_mill_yard".into(),
            inside: None,
            world: "wend".into(),
            name: "Mill yard".into(),
            look: "A yard.".into(),
            pictures: vec![],
            plans,
            model: None,
            hour: None,
            people: IndexMap::new(),
            anchors: IndexMap::new(),
        }
    }

    /// A watch passed in the same scene swaps the day plan for the night one, frame included, and
    /// back at dawn; another watch of the same hour changes nothing (MAP-39). A place with no
    /// plans still says the hour (CON-159).
    #[test]
    fn the_plan_follows_the_clock_within_a_scene() {
        let scene = yard(vec![
            plan("yard-day-light", Time::Day, Theme::Light, 0.0),
            plan("yard-day-dark", Time::Day, Theme::Dark, 0.0),
            plan("yard-night-light", Time::Night, Theme::Light, -10.0),
        ]);
        let day = seat_place(&scene, None, SeatHour::Day, None);
        assert_eq!(
            day.plan_art.as_ref().map(|a| a.light.as_str()),
            Some("yard-day-light")
        );
        assert_eq!(place_at(&day, &scene, Watch::Afternoon), None);

        let night = place_at(&day, &scene, Watch::Night).expect("night swaps the plan");
        let art = night.plan_art.as_ref().expect("a night plan");
        assert_eq!(
            (art.light.as_str(), art.dark.as_deref()),
            ("yard-night-light", None)
        );
        assert_eq!(night.plan_frame_ft.as_ref().map(|f| f.west_ft), Some(-10.0));
        assert_eq!(
            (day.daylight, night.daylight),
            (Some(SeatDaylight::Day), Some(SeatDaylight::Night))
        );
        assert_eq!(place_at(&night, &scene, Watch::SmallHours), None);

        let dawn = place_at(&night, &scene, Watch::Dawn).expect("dawn brings the day back");
        let morning = SeatPlace {
            hour: Some(SeatHour::Morning),
            ..day.clone()
        };
        assert_eq!(dawn, morning);

        let bare = yard(vec![]);
        let day = seat_place(&bare, None, SeatHour::Day, None);
        let evening = place_at(&day, &bare, Watch::Evening).expect("the light turns low");
        assert_eq!(
            (evening.hour, evening.daylight, &evening.plate),
            (Some(SeatHour::Evening), Some(SeatDaylight::Day), &day.plate)
        );
    }

    /// The world's clock says the hour; where none runs, the scene does, and a scene that says
    /// nothing is by day. Only the night is `night` (CON-159).
    #[test]
    fn the_hour_is_the_clocks_else_the_scenes_else_day() {
        let (clock, stated) = (Some(Watch::Evening), Some(SeatHour::Night));
        assert_eq!(hour_of(clock, stated), SeatHour::Evening);
        assert_eq!(hour_of(None, stated), SeatHour::Night);
        assert_eq!(hour_of(None, None), SeatHour::Day);
        for (hour, light) in [
            (SeatHour::Morning, SeatDaylight::Day),
            (SeatHour::Day, SeatDaylight::Day),
            (SeatHour::Evening, SeatDaylight::Day),
            (SeatHour::Night, SeatDaylight::Night),
        ] {
            assert_eq!(daylight_of(hour), light);
        }
        let scene = ScenePictures {
            hour: stated,
            ..yard(vec![])
        };
        assert_eq!(
            facts_of(&[], &[], None, &[], Some(&scene)).hour,
            SeatHour::Night
        );
    }
}
