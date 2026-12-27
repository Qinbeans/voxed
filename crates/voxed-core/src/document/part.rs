//! A named piece of a model: a barrel, a stock, a lid.
//!
//! Every part uses the project's coordinates, so a model reads the same whether it is in one
//! part or in ten. A part that sits on another names a point of it, and one part sits on none:
//! the root. A project with a single part is a plain model.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{Point, Position};
use crate::shapes::Shape;

pub const MAIN: &str = "main";

/// What a part sits on.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct Seat {
    /// The other part.
    pub part: String,
    /// The name of a point on that part. The game finds the place by this name.
    pub point: String,
}

/// Where a part that has a file to itself goes on the part it is made for.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct Mount {
    /// The name of the point it goes on, there.
    pub point: String,
    /// Where that point is, here: [x, y, z].
    pub position: Position,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Part {
    pub name: String,
    /// `None` for the root.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on: Option<Seat>,
    /// Only for a root; any other part's is the point it sits on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mount: Option<Mount>,
    /// What it turns about in a pose, when that is not the point it sits on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub joint: Option<Position>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub points: Vec<Point>,
    /// Applied first to last: later shapes win. They cut and recolour only their own part.
    pub shapes: Vec<Shape>,
}

impl Part {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_owned(),
            on: None,
            mount: None,
            joint: None,
            points: Vec::new(),
            shapes: Vec::new(),
        }
    }

    pub fn point(&self, name: &str) -> Option<&Point> {
        self.points.iter().find(|point| point.name == name)
    }
}

impl Default for Part {
    fn default() -> Self {
        Self::new(MAIN)
    }
}
