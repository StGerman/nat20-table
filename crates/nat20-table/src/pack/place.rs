//! What a skeleton scene says of its place (TS `game/src/pack/place-records.ts`, MAP-39): the
//! place anchors it shows and the start points of its own. The place records themselves are read
//! by [`super::places`].

use nat20_seat_contract::SeatPlanFrame;
use serde::{Deserialize, Serialize};

use super::model::Model;

/// A point in feet, in a place's frame.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Feet {
    /// East.
    pub x_ft: f64,
    /// North.
    pub y_ft: f64,
    /// Up.
    pub z_ft: f64,
}

/// A place anchor a scene shows: a scene filters and renames, it never moves one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AnchorUsed {
    /// The place anchor's id.
    pub anchor: String,
    /// The id this scene knows it by, when that differs.
    #[serde(
        default,
        deserialize_with = "super::present",
        skip_serializing_if = "Option::is_none"
    )]
    pub id: Option<String>,
    /// The scene's own name for it.
    #[serde(
        default,
        deserialize_with = "super::present",
        skip_serializing_if = "Option::is_none"
    )]
    pub name: Option<String>,
}

/// A start point of one scene's own, not a thing of the place.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Spot {
    /// Its id.
    pub id: String,
    /// Its name: never a single letter.
    pub name: String,
    /// Where it is.
    pub position_ft: Feet,
}

/// Whether `text` is a plain snake_case id, as a place's ids are.
pub fn snake_id(text: &str) -> bool {
    !text.is_empty()
        && text
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

/// Whether `text` is one line and not empty.
pub fn one_line(text: &str) -> bool {
    !text.is_empty() && !text.contains(['\n', '\r', '\u{2028}', '\u{2029}'])
}

impl AnchorUsed {
    /// What is wrong with it, each fault under `at`.
    pub fn problems(&self, at: &str) -> Vec<String> {
        let mut out = Vec::new();
        if !snake_id(&self.anchor) {
            out.push(format!("{at}.anchor: a plain snake_case id"));
        }
        if self.id.as_deref().is_some_and(|id| !snake_id(id)) {
            out.push(format!("{at}.id: a plain snake_case id"));
        }
        if self.name.as_deref().is_some_and(|name| !one_line(name)) {
            out.push(format!("{at}.name: one line"));
        }
        out
    }
}

impl Spot {
    /// What is wrong with it, each fault under `at`.
    pub fn problems(&self, at: &str) -> Vec<String> {
        let mut out = Vec::new();
        if !snake_id(&self.id) {
            out.push(format!("{at}.id: a plain snake_case id"));
        }
        if !one_line(&self.name) {
            out.push(format!("{at}.name: one line"));
        } else if self.name.trim().chars().count() == 1
            && self.name.trim().chars().all(char::is_alphabetic)
        {
            out.push(format!("{at}.name: a spot is named, never lettered"));
        }
        out
    }
}

/// What kind of thing a place anchor is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AnchorKind {
    /// A thing that stands.
    Prop,
    /// A way into another place.
    Door,
    /// A way off the plan.
    Edge,
    /// A named point.
    Landmark,
}

/// The cover a prop gives.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Cover {
    /// Half cover.
    Half,
    /// Three-quarters cover.
    ThreeQuarters,
    /// Total cover.
    Total,
}

/// One anchor of a place.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlaceAnchor {
    /// A note for people editing the file.
    #[serde(
        rename = "_comment",
        default,
        deserialize_with = "super::present",
        skip_serializing_if = "Option::is_none"
    )]
    pub comment: Option<String>,
    /// Its id.
    pub id: String,
    /// What the characters call it, as the engine sends it.
    pub name: String,
    /// The same in a Russian run.
    pub name_ru: String,
    /// What kind of thing it is.
    pub kind: AnchorKind,
    /// Where it is, in the place's frame.
    pub position_ft: Feet,
    /// A prop's outline on the ground, (x, y) in feet.
    #[serde(
        default,
        deserialize_with = "super::present",
        skip_serializing_if = "Option::is_none"
    )]
    pub footprint_ft: Option<Vec<(f64, f64)>>,
    /// A prop: whether it blocks movement.
    #[serde(
        default,
        deserialize_with = "super::present",
        skip_serializing_if = "Option::is_none"
    )]
    pub solid: Option<bool>,
    /// A prop: the cover it gives.
    #[serde(
        default,
        deserialize_with = "super::present",
        skip_serializing_if = "Option::is_none"
    )]
    pub cover: Option<Cover>,
    /// A prop: how tall it stands.
    #[serde(
        default,
        deserialize_with = "super::present",
        skip_serializing_if = "Option::is_none"
    )]
    pub height_ft: Option<f64>,
    /// A door or an edge: the place on its far side.
    #[serde(
        default,
        deserialize_with = "super::present",
        skip_serializing_if = "Option::is_none"
    )]
    pub leads_to: Option<String>,
}

/// When a picture or a plan holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Time {
    /// By day.
    Day,
    /// By night.
    Night,
    /// Either (pictures only).
    Any,
}

/// Where the eye goes in a picture, for a crop.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Focus {
    /// Across, 0 to 1.
    pub x: f64,
    /// Down, 0 to 1.
    pub y: f64,
}

/// One picture of a place.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Picture {
    /// The picture in `pictures/`.
    pub file: String,
    /// When it holds.
    pub time: Time,
    /// A scene flag the party must hold for it.
    #[serde(
        default,
        deserialize_with = "super::present",
        skip_serializing_if = "Option::is_none"
    )]
    pub when: Option<String>,
    /// The person ids it draws: all must stand in the scene.
    pub people: Vec<String>,
    /// What it shows, told to the Narrator as fact.
    pub shows: String,
    /// The same in Russian.
    pub shows_ru: String,
    /// Where the eye goes.
    pub focus: Focus,
}

/// The light or dark sheet of a plan.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Theme {
    /// Light.
    Light,
    /// Dark.
    Dark,
}

/// The ground a painted plan covers, in feet in the place's frame, north up (CON-30).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Frame {
    /// West edge.
    pub west_ft: f64,
    /// East edge.
    pub east_ft: f64,
    /// South edge.
    pub south_ft: f64,
    /// North edge.
    pub north_ft: f64,
}

impl Frame {
    /// Whether a point lies on it, its edges included.
    pub fn holds(&self, x_ft: f64, y_ft: f64) -> bool {
        (self.west_ft..=self.east_ft).contains(&x_ft)
            && (self.south_ft..=self.north_ft).contains(&y_ft)
    }

    /// What is wrong with it for a place with these anchors: it holds each of them but a way off
    /// the plan, so no token stands off the sheet.
    pub fn problems(&self, anchors: &[PlaceAnchor]) -> Vec<String> {
        let mut out = Vec::new();
        if self.east_ft <= self.west_ft || self.north_ft <= self.south_ft {
            out.push("east past west and north past south".into());
        }
        for a in anchors.iter().filter(|a| a.kind != AnchorKind::Edge) {
            if !self.holds(a.position_ft.x_ft, a.position_ft.y_ft) {
                out.push(format!("holds anchor {}", a.id));
            }
        }
        out
    }
}

impl From<Frame> for SeatPlanFrame {
    fn from(f: Frame) -> Self {
        Self {
            west_ft: f.west_ft,
            east_ft: f.east_ft,
            south_ft: f.south_ft,
            north_ft: f.north_ft,
        }
    }
}

/// One painted plan of a place.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    /// The painted plan in `plans/`.
    pub file: String,
    /// When it holds: day or night.
    pub time: Time,
    /// Light or dark sheet.
    pub theme: Theme,
    /// The ground it covers.
    pub frame_ft: Frame,
}

/// The ground under a place.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Ground {
    /// Open sky.
    Open,
    /// A yard.
    Yard,
    /// Indoors.
    Indoors,
    /// A cellar.
    Cellar,
}

/// One place of a world (MAP-39), `worlds/<world>/places/<id>.json`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlaceRecord {
    /// A note for people editing the file.
    #[serde(
        rename = "_comment",
        default,
        deserialize_with = "super::present",
        skip_serializing_if = "Option::is_none"
    )]
    pub comment: Option<String>,
    /// Its id, the file's name.
    pub id: String,
    /// The place on the world's map it lies in; none for a stretch of road.
    #[serde(
        rename = "in",
        default,
        deserialize_with = "super::present",
        skip_serializing_if = "Option::is_none"
    )]
    pub inside: Option<String>,
    /// Its name.
    pub name: String,
    /// Its Russian name.
    pub name_ru: String,
    /// The ground under it.
    pub ground: Ground,
    /// What you see on arrival.
    pub look: String,
    /// The same in Russian.
    pub look_ru: String,
    /// Its anchors.
    pub anchors: Vec<PlaceAnchor>,
    /// Its pictures, in pick order.
    #[serde(default)]
    pub pictures: Vec<Picture>,
    /// Its painted plans.
    #[serde(default)]
    pub plans: Vec<Plan>,
    /// The place as a model (CON-159). A place with one needs no painted plans.
    #[serde(
        default,
        deserialize_with = "super::present",
        skip_serializing_if = "Option::is_none"
    )]
    pub model: Option<Model>,
}

/// Whether `text` is a picture's file name: `<name>.jpg`, lower-case letters, digits and `-`.
fn jpg(text: &str) -> bool {
    picture_file(text, ".jpg")
}

/// The same for a model's pictures, `<name>.webp`.
pub fn webp(text: &str) -> bool {
    picture_file(text, ".webp")
}

fn picture_file(text: &str, ending: &str) -> bool {
    text.strip_suffix(ending).is_some_and(|stem| {
        !stem.is_empty()
            && stem
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    })
}
/// Takes one rule's verdict: whether it holds, where in the record, and what it asks.
type Check<'a> = dyn FnMut(bool, String, &str) + 'a;

/// What an id must be.
const SNAKE: &str = "a plain snake_case id";
/// What a picture's file must be named.
const JPG: &str = "<name>.jpg: lower-case letters, digits and -";

impl PlaceRecord {
    /// The rules the TS schema adds to the record's shape, each `path: message`. Every rule is
    /// checked even when an earlier one fails, as zod 4 runs an object's refinements after its
    /// fields' failed checks (those failures go on, they don't abort).
    pub fn problems(&self) -> Vec<String> {
        let mut out = Vec::new();
        let mut check = |ok: bool, at: String, message: &str| {
            if !ok {
                out.push(format!("{at}: {message}"));
            }
        };

        check(snake_id(&self.id), "id".into(), SNAKE);
        if let Some(inside) = &self.inside {
            check(snake_id(inside), "in".into(), SNAKE);
        }
        for (field, text) in [
            ("name", &self.name),
            ("name_ru", &self.name_ru),
            ("look", &self.look),
            ("look_ru", &self.look_ru),
        ] {
            check(one_line(text), field.into(), "one line");
        }
        check(
            !self.anchors.is_empty(),
            "anchors".into(),
            "at least one anchor",
        );
        for (i, a) in self.anchors.iter().enumerate() {
            a.problems(&format!("anchors.{i}"), &mut check);
        }
        for (i, p) in self.pictures.iter().enumerate() {
            p.problems(&format!("pictures.{i}"), &mut check);
        }
        for (i, p) in self.plans.iter().enumerate() {
            p.problems(&format!("plans.{i}"), &self.anchors, &mut check);
        }
        // Every place has a map (Stas, 2026-12-17; MAP-56): "Who's where" never stands on a blank
        // page. A model is one too (CON-159). The app dims the light night plan on a dark sheet, so none is drawn night-dark.
        for (time, theme, name) in [
            (Time::Day, Theme::Light, "day light"),
            (Time::Day, Theme::Dark, "day dark"),
            (Time::Night, Theme::Light, "night light"),
        ] {
            let has = |p: &Plan| p.time == time && p.theme == theme;
            check(
                self.model.is_some() || self.plans.iter().any(has),
                "plans".into(),
                &format!("a {name} plan"),
            );
        }
        if let Some(model) = &self.model {
            out.extend(model.problems(&self.anchors));
        }
        out
    }
}

impl PlaceAnchor {
    fn problems(&self, at: &str, check: &mut Check<'_>) {
        let a = self;
        check(snake_id(&a.id), format!("{at}.id"), SNAKE);
        check(one_line(&a.name), format!("{at}.name"), "one line");
        check(one_line(&a.name_ru), format!("{at}.name_ru"), "one line");
        if let Some(footprint) = &a.footprint_ft {
            check(
                footprint.len() >= 3,
                format!("{at}.footprint_ft"),
                "at least 3 points",
            );
        }
        if let Some(height) = a.height_ft {
            check(height > 0.0, format!("{at}.height_ft"), "more than 0");
        }
        if let Some(to) = &a.leads_to {
            check(snake_id(to), format!("{at}.leads_to"), SNAKE);
        }
        let prop = a.kind == AnchorKind::Prop;
        check(
            !prop || (a.footprint_ft.is_some() && a.solid.is_some() && a.height_ft.is_some()),
            at.to_owned(),
            "a prop needs footprint_ft, solid and height_ft",
        );
        check(
            prop || (a.footprint_ft.is_none()
                && a.solid.is_none()
                && a.cover.is_none()
                && a.height_ft.is_none()),
            at.to_owned(),
            "only a prop has footprint_ft, solid, cover or height_ft",
        );
        check(
            a.kind != AnchorKind::Door || a.leads_to.is_some(),
            at.to_owned(),
            "a door needs leads_to",
        );
        check(
            a.leads_to.is_none() || matches!(a.kind, AnchorKind::Door | AnchorKind::Edge),
            at.to_owned(),
            "only a door or an edge leads to a place",
        );
    }
}

impl Picture {
    fn problems(&self, at: &str, check: &mut Check<'_>) {
        let p = self;
        check(jpg(&p.file), format!("{at}.file"), JPG);
        if let Some(when) = &p.when {
            check(snake_id(when), format!("{at}.when"), SNAKE);
        }
        for (j, who) in p.people.iter().enumerate() {
            check(snake_id(who), format!("{at}.people.{j}"), SNAKE);
        }
        check(one_line(&p.shows), format!("{at}.shows"), "one line");
        check(one_line(&p.shows_ru), format!("{at}.shows_ru"), "one line");
        let unit = |v: f64| (0.0..=1.0).contains(&v);
        check(
            unit(p.focus.x) && unit(p.focus.y),
            format!("{at}.focus"),
            "0 to 1",
        );
    }
}

impl Plan {
    fn problems(&self, at: &str, anchors: &[PlaceAnchor], check: &mut Check<'_>) {
        let p = self;
        check(jpg(&p.file), format!("{at}.file"), JPG);
        check(p.time != Time::Any, format!("{at}.time"), "day or night");
        for fault in p.frame_ft.problems(anchors) {
            check(false, format!("{at}.frame_ft"), &fault);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(plans: Vec<Plan>) -> PlaceRecord {
        PlaceRecord {
            comment: None,
            id: "lane".into(),
            inside: None,
            name: "The lane".into(),
            name_ru: "Тропа".into(),
            ground: Ground::Open,
            look: "A lane.".into(),
            look_ru: "Тропа.".into(),
            anchors: vec![PlaceAnchor {
                comment: None,
                id: "stone".into(),
                name: "the stone".into(),
                name_ru: "камень".into(),
                kind: AnchorKind::Landmark,
                position_ft: Feet {
                    x_ft: 30.0,
                    y_ft: 0.0,
                    z_ft: 0.0,
                },
                footprint_ft: None,
                solid: None,
                cover: None,
                height_ft: None,
                leads_to: None,
            }],
            pictures: vec![],
            plans,
            model: None,
        }
    }

    fn plan(time: Time, theme: Theme, east_ft: f64) -> Plan {
        Plan {
            file: "lane.jpg".into(),
            time,
            theme,
            frame_ft: Frame {
                west_ft: -10.0,
                east_ft,
                south_ft: -10.0,
                north_ft: 10.0,
            },
        }
    }

    /// Every place has a map (MAP-56): a place with no plans, or without one of day light, day
    /// dark and night light, is refused; the three together pass.
    #[test]
    fn a_place_needs_a_day_light_a_day_dark_and_a_night_light_plan() {
        let none = record(vec![]).problems();
        for want in ["a day light plan", "a day dark plan", "a night light plan"] {
            assert!(
                none.iter().any(|p| p == &format!("plans: {want}")),
                "{none:?}"
            );
        }
        let no_dark = record(vec![
            plan(Time::Day, Theme::Light, 40.0),
            plan(Time::Night, Theme::Light, 40.0),
        ]);
        assert_eq!(
            no_dark.problems(),
            vec!["plans: a day dark plan".to_string()]
        );
        let all = record(vec![
            plan(Time::Day, Theme::Light, 40.0),
            plan(Time::Day, Theme::Dark, 40.0),
            plan(Time::Night, Theme::Light, 40.0),
        ]);
        assert_eq!(all.problems(), Vec::<String>::new());
    }

    /// A model is a map too (CON-159): a place with one needs no painted plans, and the model's
    /// own faults are the record's.
    #[test]
    fn a_place_with_a_model_needs_no_plans() {
        let model = |anchor: &str| {
            serde_json::from_str(&format!(
                r#"{{"frame_ft":{{"west_ft":-10,"east_ft":40,"south_ft":-10,"north_ft":10}},"ground":"lane.webp",
                "solids":[{{"shape":"box","anchor":"{anchor}","skin":"stone"}}],"around":{{"land":"wood"}}}}"#
            ))
            .expect("a model")
        };
        let mut lane = record(vec![]);
        lane.anchors[0].kind = AnchorKind::Prop;
        lane.anchors[0].footprint_ft = Some(vec![(29.0, -1.0), (31.0, -1.0), (30.0, 1.0)]);
        lane.anchors[0].solid = Some(true);
        lane.anchors[0].height_ft = Some(4.0);
        lane.model = Some(model("stone"));
        assert_eq!(lane.problems(), Vec::<String>::new());
        lane.model = Some(model("tree"));
        assert_eq!(
            lane.problems(),
            ["model.solids.0: the place has no anchor tree".to_string()]
        );
    }

    /// A plan's frame holds every anchor but an edge, so no token stands off the painted sheet.
    #[test]
    fn a_plans_frame_holds_every_anchor_but_an_edge() {
        let short = record(vec![
            plan(Time::Day, Theme::Light, 20.0),
            plan(Time::Day, Theme::Dark, 40.0),
            plan(Time::Night, Theme::Light, 40.0),
        ]);
        assert_eq!(
            short.problems(),
            vec!["plans.0.frame_ft: holds anchor stone".to_string()]
        );
        let mut edge = short.clone();
        edge.anchors[0].kind = AnchorKind::Edge;
        assert_eq!(edge.problems(), Vec::<String>::new());
    }
}
