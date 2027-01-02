//! A place as a model (CON-159, nat20-app `docs/who-is-where-design.md`): one baked picture of its
//! ground, the plain solids that stand on it and the skins they wear, in feet in the place's own
//! frame, for a window that draws the place itself. It holds what anybody standing there sees and
//! nothing of who is there: the people are in the event's `positions`.

use std::collections::BTreeMap;

use nat20_api_contract::PointFt;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::SeatPlanFrame;

/// A place as a model. Points are `[east, north]` in feet; heights are above the ground.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SeatModel {
    /// The ground the model covers, north up. Every solid and lamp is inside it.
    pub frame_ft: SeatPlanFrame,
    /// The art path of the ground's one picture, which covers the whole frame. It has no light,
    /// shadow or standing thing painted in.
    pub ground: String,
    /// What stands there.
    pub solids: Vec<SeatSolid>,
    /// The skins the solids wear, by the name a solid calls them.
    pub skins: BTreeMap<String, SeatSkin>,
    /// The lights that burn here once it is dark.
    pub lamps: Vec<SeatLamp>,
    /// What lies past the frame.
    pub around: SeatAround,
}

/// One thing that stands in a place, tagged by its `shape`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "shape", rename_all = "snake_case")]
pub enum SeatSolid {
    /// Four walls under a pitched roof.
    House {
        /// Its four corners, in order around it. The ridge runs along the first edge, from the
        /// first corner to the second.
        footprint_ft: Vec<[f64; 2]>,
        /// How high the walls stand, to the eaves.
        wall_ft: f64,
        /// How high the ridge stands.
        ridge_ft: f64,
        /// The roof's skin.
        roof: String,
        /// The long walls' skin.
        walls: String,
        /// The skin of the two walls under the gables.
        gable: String,
    },
    /// A thing that runs along a line: a hedge, a fence, a wall of a room.
    Line {
        /// The line's points, two or more.
        points_ft: Vec<[f64; 2]>,
        /// How high it stands.
        height_ft: f64,
        /// How thick it is, half to each side of the line.
        thick_ft: f64,
        /// Its skin.
        skin: String,
    },
    /// A thing with upright sides and a flat top: a cart, a trough, a table.
    Box {
        /// Its outline, three points or more, in order around it.
        footprint_ft: Vec<[f64; 2]>,
        /// How high it stands.
        height_ft: f64,
        /// The sides' skin, and the top's when `top` is absent.
        skin: String,
        /// The top's own skin.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        top: Option<String>,
    },
    /// A flat thing that stands on its edge: a gate's leaf, a wheel, a tree cut out of its picture.
    Board {
        /// One end of its foot.
        from_ft: [f64; 2],
        /// The other end.
        to_ft: [f64; 2],
        /// How high above the ground it begins: 0 for what stands on it.
        base_ft: f64,
        /// How tall it is, from there.
        height_ft: f64,
        /// How thick it is: 0 for a cut-out.
        thick_ft: f64,
        /// Its skin, stretched over it once.
        skin: String,
    },
}

/// A picture a solid wears.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SeatSkin {
    /// Its art path.
    pub art: String,
    /// How many feet across one copy of it covers, for a picture that repeats. It repeats both
    /// ways in its own proportions, from the face's lower west or south corner; along a `line` it
    /// repeats lengthwise only and is stretched to the height. Absent, it is stretched over each
    /// face once, a gabled wall counting as the box around it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub span_ft: Option<f64>,
    /// Whether its clear parts are cut away, so that the shadow follows the drawing's outline.
    pub cut: bool,
}

/// A light that burns in a place once it is dark.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SeatLamp {
    /// Where its flame is.
    pub at_ft: PointFt,
    /// How far its light reaches.
    pub reach_ft: f64,
}

/// What lies past a model's frame.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SeatAround {
    /// The land around.
    pub land: SeatLand,
    /// The roads and waters that run off the frame.
    pub runs: Vec<SeatRun>,
}

/// The land around a place.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SeatLand {
    /// Grass.
    Meadow,
    /// Trees.
    Wood,
    /// Open water.
    Water,
    /// Nothing: a room, with the dark around it.
    Indoors,
}

/// A road or a water that runs off a frame's edge.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SeatRun {
    /// What runs there.
    pub kind: SeatRunKind,
    /// The edge it crosses.
    pub edge: SeatEdge,
    /// Where on that edge it begins: feet east on the north and south edges, feet north on the
    /// west and east ones.
    pub from_ft: f64,
    /// Where it ends, past `from_ft`.
    pub to_ft: f64,
}

/// What runs off a frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SeatRunKind {
    /// A road or a path.
    Road,
    /// A river, a stream or the sea.
    Water,
}

/// An edge of a model's frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SeatEdge {
    /// The north edge.
    North,
    /// The east edge.
    East,
    /// The south edge.
    South,
    /// The west edge.
    West,
}
