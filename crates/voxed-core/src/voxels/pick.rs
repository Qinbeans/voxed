//! Which shape is it that one sees in a cell?

use crate::document::Project;
use crate::shapes::{Cell, Mode, Shape};

/// The last shape that filled or coloured the cell, or `None` for an empty one.
pub fn shape_at(project: &Project, cell: Cell) -> Option<&Shape> {
    let shapes: Vec<&Shape> = project.shapes().collect();
    let last = shapes.into_iter().rev().find(|shape| covers(shape, cell))?;
    (last.mode != Mode::Cut).then_some(last)
}

fn covers(shape: &Shape, cell: Cell) -> bool {
    let bounds = shape.bounds();
    if (0..3).any(|i| cell[i] < bounds.min[i] || cell[i] >= bounds.max[i]) {
        return false;
    }
    let mut found = false;
    shape.fill(&mut |filled| found |= filled == cell);
    found
}
