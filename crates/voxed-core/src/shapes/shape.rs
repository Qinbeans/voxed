//! One entry in a model's list of shapes.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{Cell, Geometry, Mirror, Repeat, ShapeSpec};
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
    pub repeat: Repeat,
    pub geometry: Geometry,
}

impl Shape {
    /// Call `place` for every cell, repeats and mirrored copies included.
    pub fn fill(&self, place: &mut dyn FnMut(Cell)) {
        let copies = self.mirror.copies();
        for [x, y, z] in self.repeat.offsets() {
            for copy in &copies {
                self.geometry
                    .fill(&mut |cell| place(copy.apply([cell[0] + x, cell[1] + y, cell[2] + z])));
            }
        }
    }

    /// The box around the shape, its repeats and their mirrored copies.
    pub fn bounds(&self) -> Bounds {
        let first = self.geometry.bounds();
        let row = self.repeat.offsets().last().map(|last| first.moved(last));
        let bounds = row.map_or(first, |last| first.union(last));
        let copies = self.mirror.copies().into_iter();
        copies
            .map(|copy| bounds.reflected(&copy))
            .reduce(Bounds::union)
            .unwrap_or(bounds)
    }

    /// Move it with everything that belongs to it, its mirror planes included.
    pub fn move_whole(&mut self, by: Cell) {
        self.geometry.move_by(by);
        self.mirror.move_by(by);
    }

    pub fn work(&self) -> u64 {
        self.geometry.work() * self.mirror.copies().len() as u64 * self.repeat.count as u64
    }

    pub fn check(&self) -> Result<()> {
        self.geometry.check()?;
        self.mirror.check()?;
        self.repeat.check()?;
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
