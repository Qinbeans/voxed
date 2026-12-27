//! Combine a project's shapes, first to last, into one grid.

use super::{Bounds, VoxelGrid};
use crate::config::limits::MAX_EXTENT;
use crate::document::Project;
use crate::error::{Error, Result};
use crate::shapes::Mode;

/// A project's voxels, and what each shape contributed.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Built {
    pub grid: VoxelGrid,
    /// Cells each shape changed when its turn came, in the project's order. Zero means the
    /// shape does nothing where it is.
    pub changed: Vec<usize>,
}

/// Expects a project that passes [`Project::check`], which limits the time this takes.
pub fn build(project: &Project) -> Result<Built> {
    let mut grid = VoxelGrid::new(needed_bounds(project)?);
    let mut changed = Vec::new();
    for shape in project.shapes() {
        let color = match &shape.color {
            Some(name) => project.palette.index(name)?,
            None => 0,
        };
        let mut count = 0;
        shape.fill(&mut |cell| {
            let Some(old) = grid.get_mut(cell) else {
                return;
            };
            if *old != color && (shape.mode != Mode::Recolor || *old != 0) {
                *old = color;
                count += 1;
            }
        });
        changed.push(count);
    }
    Ok(Built { grid, changed })
}

/// The box around everything that adds, since nothing else can fill a cell.
fn needed_bounds(project: &Project) -> Result<Bounds> {
    let adding = project.shapes().filter(|shape| shape.mode == Mode::Add);
    let mut total: Option<Bounds> = None;
    for shape in adding {
        let bounds = shape.bounds();
        let with = total.map_or(bounds, |total| total.union(bounds));
        if with.size().iter().any(|side| *side > MAX_EXTENT) {
            return Err(Error::too_large(format!(
                "shape {:?} covers {:?} to {:?} and would make the model {:?} voxels; a model \
                 may be at most {MAX_EXTENT} on each side",
                shape.id,
                bounds.min,
                bounds.max,
                with.size()
            )));
        }
        total = Some(with);
    }
    Ok(total.unwrap_or_default())
}
