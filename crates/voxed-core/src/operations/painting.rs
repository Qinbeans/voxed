//! Painting and erasing single voxels.
//!
//! Strokes are kept as `voxels` shapes, so they are listed, edited and undone like any
//! other. A stroke joins the last shape when that is the same kind of stroke, so painting
//! one cell at a time does not fill the list.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::shapes::free_id;
use crate::document::Project;
use crate::error::{Error, Result};
use crate::shapes::{Cell, Geometry, Mirror, Mode, Repeat, Shape};

/// What painting does to a cell.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
#[schemars(inline)]
pub enum PaintMode {
    /// Fill it, whether or not it was filled.
    #[default]
    Add,
    /// Colour it only if it is filled.
    #[serde(alias = "recolour")]
    Recolor,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PaintVoxels {
    /// The cells to paint, as [[x, y, z], ...].
    pub cells: Vec<Cell>,
    /// Name of a palette colour.
    pub color: String,
    /// "add" (default) also fills empty cells; "recolor" colours only filled ones.
    #[serde(default)]
    pub mode: PaintMode,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EraseVoxels {
    /// The cells to empty, as [[x, y, z], ...].
    pub cells: Vec<Cell>,
}

pub fn paint(project: &mut Project, paint: &PaintVoxels) -> Result<String> {
    project.palette.position(&paint.color)?;
    let mode = match paint.mode {
        PaintMode::Add => Mode::Add,
        PaintMode::Recolor => Mode::Recolor,
    };
    stroke(project, &paint.cells, mode, Some(&paint.color))
}

pub fn erase(project: &mut Project, erase: &EraseVoxels) -> Result<String> {
    stroke(project, &erase.cells, Mode::Cut, None)
}

fn stroke(
    project: &mut Project,
    cells: &[Cell],
    mode: Mode,
    color: Option<&String>,
) -> Result<String> {
    if cells.is_empty() {
        return Err(Error::invalid(
            "cells is empty: give at least one [x, y, z]",
        ));
    }
    let id = free_id(project, "voxels");
    let shapes = project.shapes_mut();
    let joins = shapes.last().is_some_and(|last| {
        matches!(last.geometry, Geometry::Voxels { .. })
            && last.mode == mode
            && last.color.as_ref() == color
            && last.mirror.is_none()
            && last.repeat.is_none()
    });
    if !joins {
        shapes.push(Shape {
            id,
            mode,
            color: color.cloned(),
            mirror: Mirror::default(),
            repeat: Repeat::default(),
            geometry: Geometry::Voxels { cells: Vec::new() },
        });
    }
    let last = shapes.len() - 1;
    let shape = &mut shapes[last];
    if let Geometry::Voxels { cells: have } = &mut shape.geometry {
        have.extend(cells);
        have.sort_unstable();
        have.dedup();
    }
    shape.check()?;
    Ok(shape.id.clone())
}
