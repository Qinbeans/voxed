//! Combine each part's shapes, first to last, into one grid.

use super::{Bounds, VoxelGrid};
use crate::config::limits::{MAX_EXTENT, MAX_ROOM};
use crate::document::{Palette, Part, Project};
use crate::error::{Error, Result};
use crate::shapes::Mode;

/// A project's voxels, part by part in the project's order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Built {
    pub parts: Vec<BuiltPart>,
}

/// A part's voxels, and what each of its shapes contributed.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BuiltPart {
    pub grid: VoxelGrid,
    /// Cells each shape changed when its turn came, in the part's order. Zero means the shape
    /// does nothing where it is.
    pub changed: Vec<usize>,
}

impl Built {
    /// Every part's voxels. Where parts overlap, both count.
    pub fn count(&self) -> usize {
        self.parts.iter().map(|part| part.grid.count()).sum()
    }

    /// The box around all parts, or `None` when there are no voxels.
    pub fn filled_bounds(&self) -> Option<Bounds> {
        let bounds = self.parts.iter().filter_map(|p| p.grid.filled_bounds());
        bounds.reduce(Bounds::union)
    }
}

/// Expects a project that passes [`Project::check`], which limits the time this takes.
pub fn build(project: &Project) -> Result<Built> {
    let bounds: Vec<Bounds> = project
        .parts
        .iter()
        .map(|part| needed_bounds(part).map_err(|error| in_part(project, part, error)))
        .collect::<Result<_>>()?;
    let room: u64 = bounds.iter().map(Bounds::volume).sum();
    if room > MAX_ROOM {
        return Err(Error::too_large(format!(
            "the boxes around the parts hold {room} cells between them; the most allowed is \
             {MAX_ROOM}. Make the largest parts smaller"
        )));
    }
    let parts = project.parts.iter().zip(bounds);
    let parts = parts.map(|(part, bounds)| build_part(part, bounds, &project.palette));
    Ok(Built {
        parts: parts.collect::<Result<_>>()?,
    })
}

fn build_part(part: &Part, bounds: Bounds, palette: &Palette) -> Result<BuiltPart> {
    let mut grid = VoxelGrid::new(bounds);
    let mut changed = Vec::new();
    for shape in &part.shapes {
        let color = match &shape.color {
            Some(name) => palette.index(name)?,
            None => 0,
        };
        let worn = shape.weather.colors.iter();
        let worn: Vec<u8> = worn
            .map(|name| palette.index(name))
            .collect::<Result<_>>()?;
        let mut count = 0;
        shape.fill(&mut |cell| {
            let color = shape.weather.pick(cell).map_or(color, |n| worn[n]);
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
    Ok(BuiltPart { grid, changed })
}

/// The box around everything that adds, since nothing else can fill a cell.
fn needed_bounds(part: &Part) -> Result<Bounds> {
    let adding = part.shapes.iter().filter(|shape| shape.mode == Mode::Add);
    let mut total: Option<Bounds> = None;
    for shape in adding {
        let bounds = shape.bounds();
        let with = total.map_or(bounds, |total| total.union(bounds));
        if with.size().iter().any(|side| *side > MAX_EXTENT) {
            return Err(Error::too_large(format!(
                "shape {:?} covers {:?} to {:?} and would make the part {:?} voxels; a part may \
                 be at most {MAX_EXTENT} on each side, and a larger model needs several parts",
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

/// Says which part, when there is a choice.
fn in_part(project: &Project, part: &Part, error: Error) -> Error {
    match project.parts.len() {
        1 => error,
        _ => error.within(format!("part {:?}", part.name)),
    }
}
