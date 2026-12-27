//! One entry in a model's list of shapes.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{Cell, Geometry, Mirror, ShapeSpec};
use crate::error::{Error, Result};
use crate::voxels::Bounds;

/// What a shape does to the cells it covers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
#[schemars(inline)]
pub enum Mode {
    /// Fill them, replacing what was there.
    #[default]
    Add,
    /// Empty them.
    Cut,
    /// Change the colour of the filled ones only.
    #[serde(alias = "recolour")]
    Recolor,
}

/// Stored and sent as a [`ShapeSpec`]; this form can only hold a valid combination.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(into = "ShapeSpec", try_from = "ShapeSpec")]
pub struct Shape {
    pub id: String,
    pub mode: Mode,
    /// A palette colour's name; `None` exactly when the shape cuts.
    pub color: Option<String>,
    pub mirror: Mirror,
    pub geometry: Geometry,
}

impl Shape {
    /// Call `place` for every cell, mirrored copies included.
    pub fn fill(&self, place: &mut dyn FnMut(Cell)) {
        for copy in self.mirror.copies() {
            self.geometry.fill(&mut |cell| place(copy.apply(cell)));
        }
    }

    /// The box around the shape and its mirrored copies.
    pub fn bounds(&self) -> Bounds {
        let bounds = self.geometry.bounds();
        let copies = self.mirror.copies().into_iter();
        copies
            .map(|copy| bounds.reflected(&copy))
            .reduce(Bounds::union)
            .unwrap_or(bounds)
    }

    pub fn work(&self) -> u64 {
        self.geometry.work() * self.mirror.copies().len() as u64
    }

    pub fn check(&self) -> Result<()> {
        self.geometry.check()?;
        self.mirror.check()?;
        match (self.mode, &self.color) {
            (Mode::Cut, Some(_)) => Err(Error::invalid(
                "a shape that cuts has no color: leave color out, or use mode \"add\" or \
                 \"recolor\"",
            )),
            (Mode::Add | Mode::Recolor, None) => Err(Error::invalid(
                "color is missing: give the name of a palette colour, or use mode \"cut\"",
            )),
            _ => Ok(()),
        }
    }
}
