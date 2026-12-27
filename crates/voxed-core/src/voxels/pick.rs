//! Which shape is it that one sees in a cell?

use crate::document::Project;
use crate::shapes::{Cell, Mode, Shape};

/// The last shape that filled or coloured the cell, or `None` for an empty one. Where parts
/// overlap, the first part's.
pub fn shape_at(project: &Project, cell: Cell) -> Option<&Shape> {
    project.parts.iter().find_map(|part| {
        let latest_first = part.shapes.iter().rev();
        let mut covering = latest_first.filter(|shape| covers(shape, cell));
        let last = covering.next()?;
        // Colouring an empty cell leaves it empty, so look for what filled it.
        let filler = std::iter::once(last)
            .chain(covering)
            .find(|shape| shape.mode != Mode::Recolor)?;
        (filler.mode == Mode::Add).then_some(last)
    })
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
