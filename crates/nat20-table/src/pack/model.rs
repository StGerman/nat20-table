//! A place as a model (CON-159, nat20-app `docs/who-is-where-design.md` §5): what a place record's
//! optional `model` says stands there, checked against the record's own anchors, and the seat's
//! [`SeatModel`] made from it. The skins are a world's, shared by its places:
//! `places/skins/skins.json` names each one, and a solid wears it by that name.

use std::{collections::BTreeMap, path::Path};

use indexmap::IndexMap;
use nat20_api_contract::PointFt;
use nat20_seat_contract::{
    SeatAround, SeatEdge, SeatLamp, SeatLand, SeatModel, SeatRun, SeatRunKind, SeatSkin, SeatSolid,
};
use serde::{Deserialize, Serialize};

use super::{
    place::{AnchorKind, Feet, Frame, PlaceAnchor, snake_id, webp},
    places::to_outline,
    read_json,
};

/// What a model's picture must be named.
const WEBP: &str = "<name>.webp: lower-case letters, digits and -";
/// How far past a wall's face a door's own point may lie, in feet: a door stands in its wall.
const DOOR_IN_WALL_FT: f64 = 2.0;
/// How much room a person takes upward, in feet: what hangs higher stands on nobody's point.
const HEADROOM_FT: f64 = 6.0;
/// What a board with no thickness of its own counts as when it crosses a point, in feet.
const CARD_FT: f64 = 0.1;

/// Points on the ground in order, (x, y) in feet.
type Outline = Vec<(f64, f64)>;

/// A place's model as its record states it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Model {
    /// The ground it covers.
    pub frame_ft: Frame,
    /// The baked picture of that ground in `places/ground/`.
    pub ground: String,
    /// What stands on it.
    pub solids: Vec<Solid>,
    /// The lights that burn once it is dark.
    #[serde(default)]
    pub lamps: Vec<Lamp>,
    /// What lies past the frame.
    pub around: Around,
}

/// One thing that stands in a place. `anchor` names the anchor it draws, so it may stand on that
/// one's point; a house or a box with a prop's name takes the prop's outline and height, so a
/// picture never differs from what the engine measures.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "shape", rename_all = "snake_case", deny_unknown_fields)]
pub enum Solid {
    /// Four walls under a pitched roof, the ridge along the outline's first edge.
    House {
        /// The prop it is.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        anchor: Option<String>,
        /// Its four corners, when it is no prop.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        footprint_ft: Option<Outline>,
        /// How high the walls stand.
        wall_ft: f64,
        /// How high the ridge stands, when it is no prop.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        ridge_ft: Option<f64>,
        /// The roof's skin.
        roof: String,
        /// The long walls' skin.
        walls: String,
        /// The gabled walls' skin.
        gable: String,
    },
    /// A thing along a line.
    Line {
        /// The anchor it draws.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        anchor: Option<String>,
        /// Its points.
        points_ft: Outline,
        /// How high it stands.
        height_ft: f64,
        /// How thick it is.
        thick_ft: f64,
        /// Its skin.
        skin: String,
    },
    /// A thing with upright sides and a flat top.
    Box {
        /// The prop it is.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        anchor: Option<String>,
        /// Its outline, when it is no prop.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        footprint_ft: Option<Outline>,
        /// How high it stands, when it is no prop.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        height_ft: Option<f64>,
        /// The sides' skin.
        skin: String,
        /// The top's, when it is another.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        top: Option<String>,
    },
    /// A flat thing on its edge.
    Board {
        /// The anchor it draws.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        anchor: Option<String>,
        /// One end of its foot.
        from_ft: (f64, f64),
        /// The other end.
        to_ft: (f64, f64),
        /// How high it begins.
        #[serde(default)]
        base_ft: f64,
        /// How tall it is.
        height_ft: f64,
        /// How thick it is.
        #[serde(default)]
        thick_ft: f64,
        /// Its skin.
        skin: String,
    },
}

/// A light that burns in the place once it is dark.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lamp {
    /// Where its flame is.
    pub at_ft: Feet,
    /// How far its light reaches.
    pub reach_ft: f64,
}

/// What lies past the frame.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Around {
    /// The land around.
    pub land: SeatLand,
    /// The roads and waters that run off it.
    #[serde(default)]
    pub runs: Vec<Run>,
}

/// A road or a water that runs off an edge.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Run {
    /// What runs there.
    pub kind: SeatRunKind,
    /// The edge it crosses.
    pub edge: SeatEdge,
    /// Where on the edge it begins.
    pub from_ft: f64,
    /// Where it ends.
    pub to_ft: f64,
}

/// One skin of a world, as `places/skins/skins.json` lists it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Skin {
    /// The picture in `places/skins/`.
    pub file: String,
    /// How many feet across one copy of it covers; absent, it is stretched over each face once.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub span_ft: Option<f64>,
    /// Whether its clear parts are cut away.
    #[serde(default)]
    pub cut: bool,
}

/// A world's skins by name.
pub type Skins = IndexMap<String, Skin>;

/// The world's skins and what is wrong with their list; none for a world with no list.
pub fn read_skins(world: &Path) -> (Skins, Vec<String>) {
    let folder = world.join("places/skins");
    let file = folder.join("skins.json");
    if !file.exists() {
        return (Skins::new(), vec![]);
    }
    let skins: Skins = match read_json(&file) {
        Ok(skins) => skins,
        Err(fault) => {
            return (
                Skins::new(),
                vec![format!("places/skins/skins.json: {fault}")],
            );
        }
    };
    let mut out = Vec::new();
    for (name, skin) in &skins {
        let at = format!("places/skins/skins.json {name}");
        if !snake_id(name) {
            out.push(format!("{at}: a plain snake_case id"));
        }
        if !webp(&skin.file) {
            out.push(format!("{at}.file: {WEBP}"));
        } else if !folder.join(&skin.file).exists() {
            out.push(format!("{at}: skins/{} is missing", skin.file));
        }
        if skin.span_ft.is_some_and(|s| s <= 0.0) {
            out.push(format!("{at}.span_ft: more than 0"));
        }
    }
    (skins, out)
}

/// The outline and height a solid stands by: its prop's, or its own.
fn stands(
    anchor: Option<&String>,
    own: (Option<&Outline>, Option<f64>),
    anchors: &[PlaceAnchor],
) -> Result<(Vec<[f64; 2]>, f64), String> {
    let (outline, height) = match (anchor, own) {
        (None, (Some(outline), Some(height))) => (outline, height),
        (None, _) => return Err("its outline and height, or the prop it is".into()),
        (Some(id), (None, None)) => {
            let a = known(id, anchors)?;
            match (&a.footprint_ft, a.height_ft) {
                (Some(outline), Some(height)) => (outline, height),
                _ => return Err(format!("{id} is no prop, so it has no outline to stand by")),
            }
        }
        (Some(id), _) => {
            return Err(format!(
                "the outline and height are {id}'s own: leave them out"
            ));
        }
    };
    Ok((outline.iter().map(|&(x, y)| [x, y]).collect(), height))
}

fn known<'a>(id: &str, anchors: &'a [PlaceAnchor]) -> Result<&'a PlaceAnchor, String> {
    anchors
        .iter()
        .find(|a| a.id == id)
        .ok_or_else(|| format!("the place has no anchor {id}"))
}

impl Solid {
    /// The anchor it draws.
    fn anchor(&self) -> Option<&String> {
        match self {
            Self::House { anchor, .. }
            | Self::Line { anchor, .. }
            | Self::Box { anchor, .. }
            | Self::Board { anchor, .. } => anchor.as_ref(),
        }
    }

    /// The seat's solid, or why it can't be made.
    fn seat(&self, anchors: &[PlaceAnchor]) -> Result<SeatSolid, String> {
        if let Some(id) = self.anchor() {
            known(id, anchors)?;
        }
        Ok(match self {
            Self::House {
                anchor,
                footprint_ft,
                wall_ft,
                ridge_ft,
                roof,
                walls,
                gable,
            } => {
                let own = (footprint_ft.as_ref(), *ridge_ft);
                let (footprint_ft, ridge_ft) = stands(anchor.as_ref(), own, anchors)?;
                SeatSolid::House {
                    footprint_ft,
                    wall_ft: *wall_ft,
                    ridge_ft,
                    roof: roof.clone(),
                    walls: walls.clone(),
                    gable: gable.clone(),
                }
            }
            Self::Line {
                points_ft,
                height_ft,
                thick_ft,
                skin,
                ..
            } => SeatSolid::Line {
                points_ft: points_ft.iter().map(|&(x, y)| [x, y]).collect(),
                height_ft: *height_ft,
                thick_ft: *thick_ft,
                skin: skin.clone(),
            },
            Self::Box {
                anchor,
                footprint_ft,
                height_ft,
                skin,
                top,
            } => {
                let own = (footprint_ft.as_ref(), *height_ft);
                let (footprint_ft, height_ft) = stands(anchor.as_ref(), own, anchors)?;
                SeatSolid::Box {
                    footprint_ft,
                    height_ft,
                    skin: skin.clone(),
                    top: top.clone(),
                }
            }
            Self::Board {
                from_ft,
                to_ft,
                base_ft,
                height_ft,
                thick_ft,
                skin,
                ..
            } => SeatSolid::Board {
                from_ft: [from_ft.0, from_ft.1],
                to_ft: [to_ft.0, to_ft.1],
                base_ft: *base_ft,
                height_ft: *height_ft,
                thick_ft: *thick_ft,
                skin: skin.clone(),
            },
        })
    }
}

/// The points of a solid's foot.
fn foot(solid: &SeatSolid) -> Outline {
    let points: &[[f64; 2]] = match solid {
        SeatSolid::House { footprint_ft, .. } | SeatSolid::Box { footprint_ft, .. } => footprint_ft,
        SeatSolid::Line { points_ft, .. } => points_ft,
        SeatSolid::Board { from_ft, to_ft, .. } => &[*from_ft, *to_ft],
    };
    points.iter().map(|&[x, y]| (x, y)).collect()
}

/// The outermost points of the ground a solid covers: a thing along a line reaches half its
/// thickness to each side of it, and ends where the line does.
fn reach(solid: &SeatSolid) -> Outline {
    let foot = foot(solid);
    let (SeatSolid::Line { thick_ft, .. } | SeatSolid::Board { thick_ft, .. }) = solid else {
        return foot;
    };
    foot.windows(2)
        .flat_map(|piece| {
            let ((ax, ay), (bx, by)) = (piece[0], piece[1]);
            let long = (bx - ax).hypot(by - ay).max(f64::MIN_POSITIVE);
            let (x, y) = (
                (ay - by) / long * thick_ft / 2.0,
                (bx - ax) / long * thick_ft / 2.0,
            );
            [
                (ax + x, ay + y),
                (ax - x, ay - y),
                (bx + x, by + y),
                (bx - x, by - y),
            ]
        })
        .collect()
}

/// From where to where a solid stands, upward, in feet.
fn upward(solid: &SeatSolid) -> (f64, f64) {
    match solid {
        SeatSolid::House { ridge_ft, .. } => (0.0, *ridge_ft),
        SeatSolid::Line { height_ft, .. } | SeatSolid::Box { height_ft, .. } => (0.0, *height_ft),
        SeatSolid::Board {
            base_ft, height_ft, ..
        } => (*base_ft, base_ft + height_ft),
    }
}

/// How deep a point lies in a solid, in feet; none when it stands clear of it.
fn depth(solid: &SeatSolid, at: Feet) -> Option<f64> {
    let (base, top) = upward(solid);
    if at.z_ft >= top || at.z_ft + HEADROOM_FT <= base {
        return None;
    }
    let foot = foot(solid);
    let deep = match solid {
        SeatSolid::House { .. } | SeatSolid::Box { .. } => {
            let (inside, edge) = to_outline(at, &foot);
            if inside { edge } else { 0.0 }
        }
        SeatSolid::Line { thick_ft, .. } | SeatSolid::Board { thick_ft, .. } => {
            let half = thick_ft.max(CARD_FT) / 2.0;
            foot.windows(2)
                .map(|piece| in_piece(at, piece[0], piece[1], half))
                .fold(0.0, f64::max)
        }
    };
    (deep > 0.0).then_some(deep)
}

/// How deep a point lies in one straight piece of a line or a board, which ends square where its
/// points do; 0 or less when it stands clear of it.
fn in_piece(at: Feet, (ax, ay): (f64, f64), (bx, by): (f64, f64), half: f64) -> f64 {
    let long = (bx - ax).hypot(by - ay).max(f64::MIN_POSITIVE);
    let (dx, dy) = ((bx - ax) / long, (by - ay) / long);
    let (x, y) = (at.x_ft - ax, at.y_ft - ay);
    let (along, across) = (x * dx + y * dy, x * dy - y * dx);
    (half - across.abs()).min(along).min(long - along)
}

/// What is wrong with a solid's own numbers.
fn shape_problems(solid: &SeatSolid) -> Vec<&'static str> {
    let mut out = Vec::new();
    let mut check = |ok: bool, message| {
        if !ok {
            out.push(message);
        }
    };
    let (base, top) = upward(solid);
    check(base >= 0.0, "base_ft: 0 or more");
    check(top > base, "its height: more than 0");
    match solid {
        SeatSolid::House {
            footprint_ft,
            wall_ft,
            ridge_ft,
            ..
        } => {
            check(footprint_ft.len() == 4, "its outline: 4 corners");
            check(*wall_ft > 0.0, "wall_ft: more than 0");
            check(ridge_ft > wall_ft, "its ridge: above wall_ft");
        }
        SeatSolid::Box { footprint_ft, .. } => {
            check(footprint_ft.len() >= 3, "its outline: at least 3 points");
        }
        SeatSolid::Line {
            points_ft,
            thick_ft,
            ..
        } => {
            check(points_ft.len() >= 2, "points_ft: at least 2 points");
            check(*thick_ft > 0.0, "thick_ft: more than 0");
        }
        SeatSolid::Board {
            from_ft,
            to_ft,
            thick_ft,
            ..
        } => {
            check(from_ft != to_ft, "to_ft: another point than from_ft");
            check(*thick_ft >= 0.0, "thick_ft: 0 or more");
        }
    }
    out
}

impl Model {
    /// What is wrong with it against its own place's anchors, each `path: message`.
    pub fn problems(&self, anchors: &[PlaceAnchor]) -> Vec<String> {
        let mut out: Vec<String> = self
            .frame_ft
            .problems(anchors)
            .into_iter()
            .map(|p| format!("model.frame_ft: {p}"))
            .collect();
        if !webp(&self.ground) {
            out.push(format!("model.ground: {WEBP}"));
        }
        for (i, solid) in self.solids.iter().enumerate() {
            let at = format!("model.solids.{i}");
            out.extend(
                self.solid_problems(solid, anchors)
                    .into_iter()
                    .map(|p| format!("{at}: {p}")),
            );
        }
        for (i, lamp) in self.lamps.iter().enumerate() {
            let at = format!("model.lamps.{i}");
            if !self.frame_ft.holds(lamp.at_ft.x_ft, lamp.at_ft.y_ft) {
                out.push(format!("{at}: stands inside the frame"));
            }
            if lamp.reach_ft <= 0.0 {
                out.push(format!("{at}.reach_ft: more than 0"));
            }
        }
        for (i, run) in self.around.runs.iter().enumerate() {
            let f = self.frame_ft;
            let (least, most) = match run.edge {
                SeatEdge::North | SeatEdge::South => (f.west_ft, f.east_ft),
                SeatEdge::East | SeatEdge::West => (f.south_ft, f.north_ft),
            };
            if run.from_ft >= run.to_ft || run.from_ft < least || run.to_ft > most {
                out.push(format!(
                    "model.around.runs.{i}: from_ft before to_ft, both on its edge"
                ));
            }
        }
        out
    }

    fn solid_problems(&self, solid: &Solid, anchors: &[PlaceAnchor]) -> Vec<String> {
        let made = match solid.seat(anchors) {
            Ok(made) => made,
            Err(fault) => return vec![fault],
        };
        let mut out: Vec<String> = shape_problems(&made).into_iter().map(Into::into).collect();
        if !reach(&made).iter().all(|&(x, y)| self.frame_ft.holds(x, y)) {
            out.push("stands inside the frame".into());
        }
        for a in anchors.iter().filter(|a| Some(&a.id) != solid.anchor()) {
            let allowed = if a.kind == AnchorKind::Door {
                DOOR_IN_WALL_FT
            } else {
                0.0
            };
            if depth(&made, a.position_ft).is_some_and(|deep| deep > allowed) {
                out.push(format!("stands on anchor {}'s point", a.id));
            }
        }
        out
    }

    /// What is wrong with it against the world's files: its ground, and a skin nobody lists.
    pub fn file_problems(&self, world: &Path, skins: &Skins) -> Vec<String> {
        let mut out = Vec::new();
        if !world.join("places/ground").join(&self.ground).exists() {
            out.push(format!("model ground ground/{} is missing", self.ground));
        }
        for name in self.worn() {
            if !skins.contains_key(&name) {
                out.push(format!(
                    "model wears {name}, which skins/skins.json doesn't list"
                ));
            }
        }
        out
    }

    /// The names of all the skins its solids wear, each once.
    fn worn(&self) -> Vec<String> {
        let mut names = Vec::new();
        for solid in &self.solids {
            let each: Vec<&String> = match solid {
                Solid::House {
                    roof, walls, gable, ..
                } => vec![roof, walls, gable],
                Solid::Box { skin, top, .. } => std::iter::once(skin).chain(top).collect(),
                Solid::Line { skin, .. } | Solid::Board { skin, .. } => vec![skin],
            };
            for name in each {
                if !names.contains(name) {
                    names.push(name.clone());
                }
            }
        }
        names
    }

    /// The model as the seat is sent it, `world` being the world's folder name. What the load
    /// refuses is left out.
    pub fn seat(&self, world: &str, anchors: &[PlaceAnchor], skins: &Skins) -> SeatModel {
        let skins: BTreeMap<String, SeatSkin> = self
            .worn()
            .into_iter()
            .filter_map(|name| {
                let skin = skins.get(&name)?;
                let seat = SeatSkin {
                    art: format!("skins/{world}/{}", skin.file),
                    span_ft: skin.span_ft,
                    cut: skin.cut,
                };
                Some((name, seat))
            })
            .collect();
        SeatModel {
            frame_ft: self.frame_ft.into(),
            ground: format!("ground/{world}/{}", self.ground),
            solids: self
                .solids
                .iter()
                .filter_map(|s| s.seat(anchors).ok())
                .collect(),
            skins,
            lamps: self
                .lamps
                .iter()
                .map(|l| SeatLamp {
                    at_ft: PointFt {
                        x_ft: l.at_ft.x_ft as f32,
                        y_ft: l.at_ft.y_ft as f32,
                        z_ft: l.at_ft.z_ft as f32,
                    },
                    reach_ft: l.reach_ft,
                })
                .collect(),
            around: SeatAround {
                land: self.around.land,
                runs: self
                    .around
                    .runs
                    .iter()
                    .map(|r| SeatRun {
                        kind: r.kind,
                        edge: r.edge,
                        from_ft: r.from_ft,
                        to_ft: r.to_ft,
                    })
                    .collect(),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pack::{from_json, json::Json};

    /// The mill's yard in small: its gate, a wood pile, the mill's door and the way off the plan.
    fn anchors() -> Vec<PlaceAnchor> {
        serde_json::from_str(
            r#"[
            {"id":"gate","name":"g","name_ru":"в","kind":"door","leads_to":"lane","position_ft":{"x_ft":0,"y_ft":0,"z_ft":0}},
            {"id":"woodpile","name":"w","name_ru":"п","kind":"prop","position_ft":{"x_ft":-25,"y_ft":35,"z_ft":0},
             "footprint_ft":[[-29,33.5],[-21,33.5],[-21,36.5],[-29,36.5]],"solid":true,"height_ft":4},
            {"id":"stone","name":"s","name_ru":"к","kind":"landmark","position_ft":{"x_ft":10,"y_ft":20,"z_ft":0}},
            {"id":"mill_door","name":"d","name_ru":"д","kind":"door","leads_to":"mill","position_ft":{"x_ft":0,"y_ft":45,"z_ft":0}},
            {"id":"lane_end","name":"l","name_ru":"т","kind":"edge","position_ft":{"x_ft":0,"y_ft":-90,"z_ft":0}}]"#,
        )
        .expect("anchors")
    }

    /// A model whose solids are `solids`, read as a place record's is.
    fn model(solids: &str) -> Result<Model, String> {
        let text = format!(
            r#"{{"frame_ft":{{"west_ft":-55,"east_ft":52.5,"south_ft":-18,"north_ft":62.5}},
            "ground":"mill-yard.webp","solids":[{solids}],
            "lamps":[{{"at_ft":{{"x_ft":0,"y_ft":43,"z_ft":7}},"reach_ft":30}}],
            "around":{{"land":"meadow","runs":[{{"kind":"road","edge":"south","from_ft":-5,"to_ft":5}}]}}}}"#
        );
        let raw: Json = serde_json::from_str(&text).expect("JSON");
        from_json(&raw, "model")
    }

    fn faults(solid: &str) -> Vec<String> {
        model(solid).expect("a model").problems(&anchors())
    }

    const MILL: &str = r#"{"shape":"house","footprint_ft":[[-34,44.3],[18,44.3],[18,60],[-34,60]],
        "wall_ft":9.6,"ridge_ft":16.5,"roof":"thatch","walls":"daub","gable":"daub"}"#;

    #[test]
    fn a_yard_of_every_shape_passes_and_a_prop_lends_its_outline_and_height() {
        let yard = [
            MILL,
            r#"{"shape":"box","anchor":"woodpile","skin":"logs","top":"bark"}"#,
            r#"{"shape":"line","points_ft":[[-55,-10],[-6,-10]],"height_ft":4.5,"thick_ft":3,"skin":"hedge"}"#,
            // A leaf stands at its gate, a sign hangs over the stone's point.
            r#"{"shape":"board","anchor":"gate","from_ft":[-4,0],"to_ft":[4,0],"height_ft":4,"thick_ft":0.3,"skin":"planks"}"#,
            r#"{"shape":"board","from_ft":[8,20],"to_ft":[12,20],"base_ft":7,"height_ft":2,"thick_ft":0.3,"skin":"planks"}"#,
            // It ends a foot short of the stone, however thick it is.
            r#"{"shape":"board","from_ft":[8,20],"to_ft":[9,20],"height_ft":2,"thick_ft":3,"skin":"planks"}"#,
        ]
        .join(",");
        let model = model(&yard).expect("a model");
        assert_eq!(model.problems(&anchors()), Vec::<String>::new());

        let skins: Skins = serde_json::from_str(
            r#"{"logs":{"file":"logs.webp","span_ft":8},"bark":{"file":"bark.webp"},
                "hedge":{"file":"hedge.webp","cut":true},"unworn":{"file":"unworn.webp"}}"#,
        )
        .expect("skins");
        let seat = model.seat("wend", &anchors(), &skins);
        assert_eq!(seat.ground, "ground/wend/mill-yard.webp");
        assert_eq!(seat.solids.len(), 6);
        assert_eq!(
            seat.solids[1],
            SeatSolid::Box {
                footprint_ft: vec![[-29.0, 33.5], [-21.0, 33.5], [-21.0, 36.5], [-29.0, 36.5]],
                height_ft: 4.0,
                skin: "logs".into(),
                top: Some("bark".into()),
            }
        );
        // Only what is worn goes out.
        let sent: Vec<(&str, &str, bool)> = seat
            .skins
            .iter()
            .map(|(name, s)| (name.as_str(), s.art.as_str(), s.cut))
            .collect();
        assert_eq!(
            sent,
            [
                ("bark", "skins/wend/bark.webp", false),
                ("hedge", "skins/wend/hedge.webp", true),
                ("logs", "skins/wend/logs.webp", false),
            ]
        );
    }

    #[test]
    fn a_solid_that_leaves_the_frame_or_hides_a_point_is_refused() {
        for (solid, fault) in [
            (
                r#"{"shape":"line","points_ft":[[-60,-10],[-6,-10]],"height_ft":4,"thick_ft":3,"skin":"hedge"}"#,
                "stands inside the frame",
            ),
            // Its foot runs along the edge, so half of it lies past.
            (
                r#"{"shape":"line","points_ft":[[-55,10],[-55,40]],"height_ft":4,"thick_ft":3,"skin":"hedge"}"#,
                "stands inside the frame",
            ),
            // A thing as thin as paper still crosses a point.
            (
                r#"{"shape":"board","from_ft":[8,20],"to_ft":[12,20],"height_ft":2,"skin":"planks"}"#,
                "stands on anchor stone's point",
            ),
            (
                r#"{"shape":"box","footprint_ft":[[8,18],[12,18],[12,22],[8,22]],"height_ft":2,"skin":"logs"}"#,
                "stands on anchor stone's point",
            ),
            (
                r#"{"shape":"line","points_ft":[[5,21],[20,21]],"height_ft":4,"thick_ft":3,"skin":"hedge"}"#,
                "stands on anchor stone's point",
            ),
            // A door may lie 2 ft inside its wall, no deeper.
            (
                r#"{"shape":"box","footprint_ft":[[-30,42],[18,42],[18,60],[-30,60]],"height_ft":9,"skin":"daub"}"#,
                "stands on anchor mill_door's point",
            ),
            (
                r#"{"shape":"box","anchor":"cart","skin":"logs"}"#,
                "the place has no anchor cart",
            ),
            (
                r#"{"shape":"box","anchor":"stone","skin":"logs"}"#,
                "stone is no prop, so it has no outline to stand by",
            ),
            (
                r#"{"shape":"box","anchor":"woodpile","height_ft":5,"skin":"logs"}"#,
                "the outline and height are woodpile's own: leave them out",
            ),
            (
                r#"{"shape":"box","skin":"logs"}"#,
                "its outline and height, or the prop it is",
            ),
            (
                r#"{"shape":"board","from_ft":[1,9],"to_ft":[3,9],"height_ft":0,"skin":"planks"}"#,
                "its height: more than 0",
            ),
        ] {
            assert_eq!(faults(solid), [format!("model.solids.0: {fault}")]);
        }
        let low = MILL.replace("16.5", "9");
        assert_eq!(
            faults(&low),
            ["model.solids.0: its ridge: above wall_ft".to_string()]
        );
        assert!(
            model(r#"{"shape":"box","anchor":"woodpile","skin":"logs","colour":"red"}"#)
                .is_err_and(|e| e.contains("colour")),
            "a field nobody knows is named"
        );
    }

    #[test]
    fn a_lamp_a_run_or_a_frame_that_does_not_fit_is_refused() {
        let mut bad = model("").expect("a model");
        bad.frame_ft.north_ft = 40.0;
        bad.around.runs[0].to_ft = 60.0;
        bad.ground = "Yard.png".into();
        assert_eq!(
            bad.problems(&anchors()),
            [
                "model.frame_ft: holds anchor mill_door".to_string(),
                format!("model.ground: {WEBP}"),
                "model.lamps.0: stands inside the frame".into(),
                "model.around.runs.0: from_ft before to_ft, both on its edge".into(),
            ]
        );
    }

    #[test]
    fn the_files_and_the_skins_a_model_names_must_be_there() {
        let world = std::env::temp_dir().join(format!("nat20-model-{}", std::process::id()));
        let skins_dir = world.join("places/skins");
        assert_eq!(read_skins(&world), (Skins::new(), vec![]));
        std::fs::create_dir_all(&skins_dir).expect("skins");
        std::fs::write(
            skins_dir.join("skins.json"),
            r#"{"logs":{"file":"logs.webp"},"Bark":{"file":"bark.jpg","span_ft":0}}"#,
        )
        .expect("the list");
        let (skins, problems) = read_skins(&world);
        assert_eq!(
            problems,
            [
                "places/skins/skins.json logs: skins/logs.webp is missing".to_string(),
                "places/skins/skins.json Bark: a plain snake_case id".into(),
                format!("places/skins/skins.json Bark.file: {WEBP}"),
                "places/skins/skins.json Bark.span_ft: more than 0".into(),
            ]
        );
        let model = model(MILL).expect("a model");
        let missing = model.file_problems(&world, &skins);
        std::fs::remove_dir_all(&world).expect("cleared");
        assert_eq!(
            missing,
            [
                "model ground ground/mill-yard.webp is missing",
                "model wears thatch, which skins/skins.json doesn't list",
                "model wears daub, which skins/skins.json doesn't list",
            ]
        );
    }
}
