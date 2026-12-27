//! Projects described in numbers, for those who cannot see them.

use std::path::PathBuf;

use serde::Serialize;

use crate::document::{PaletteColor, Point};
use crate::editor::{Editor, Version};
use crate::shapes::ShapeSpec;
use crate::voxels::Bounds;

/// Painted cells listed for one shape.
const CELLS_SHOWN: usize = 48;

#[derive(Clone, Debug, Serialize)]
pub struct ModelSummary {
    pub voxels: usize,
    /// `min` to `max`, with `max` just past the last cell. `None` for an empty model.
    pub bounds: Option<Bounds>,
    pub size: Option<[i32; 3]>,
    pub shapes: usize,
}

/// What a shape does where it is.
#[derive(Clone, Debug, Serialize)]
pub struct ShapeEffect {
    pub id: String,
    /// Repeats and mirrored copies included.
    pub bounds: Bounds,
    /// Cells it changed when its turn came.
    pub changed_voxels: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub warning: Option<&'static str>,
}

/// A shape as listed. Long lists of cells are cut short.
#[derive(Clone, Debug, Serialize)]
pub struct ShapeSummary {
    /// Place in the list; later shapes win.
    pub position: usize,
    #[serde(flatten)]
    pub spec: ShapeSpec,
    /// How many cells there are, when not all of them are shown.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cells_in_all: Option<usize>,
    pub bounds: Bounds,
    pub changed_voxels: usize,
}

#[derive(Clone, Debug, Serialize)]
pub struct ColorSummary {
    #[serde(flatten)]
    pub color: PaletteColor,
    /// Its number in an exported `.vox`.
    pub index: usize,
    pub voxels: usize,
}

#[derive(Clone, Debug, Serialize)]
pub struct ProjectSummary {
    pub name: String,
    /// `None` until it is first saved, in the window.
    pub file: Option<PathBuf>,
    pub unsaved_changes: bool,
    pub model: ModelSummary,
    /// `None` when the model is too broken up to mesh.
    pub triangles: Option<usize>,
    pub undo_steps: usize,
    pub redo_steps: usize,
    pub points: Vec<Point>,
    pub palette: Vec<ColorSummary>,
}

pub fn model(version: &Version) -> ModelSummary {
    let grid = &version.built.grid;
    let bounds = grid.filled_bounds();
    ModelSummary {
        voxels: grid.count(),
        bounds,
        size: bounds.map(|bounds| bounds.size()),
        shapes: version.project.shapes().count(),
    }
}

pub fn effects(version: &Version) -> impl Iterator<Item = ShapeEffect> {
    let changed = version.built.changed.iter();
    let shapes = version.project.shapes().zip(changed);
    shapes.map(|(shape, changed)| ShapeEffect {
        id: shape.id.clone(),
        bounds: shape.bounds(),
        changed_voxels: *changed,
        warning: (*changed == 0).then_some(
            "changes nothing: it covers no filled cells to cut or recolour, or they already have \
             its colour",
        ),
    })
}

pub fn shapes(version: &Version) -> Vec<ShapeSummary> {
    let shapes = version.project.shapes().zip(effects(version)).enumerate();
    shapes
        .map(|(position, (shape, effect))| {
            let mut spec = ShapeSpec::from(shape.clone());
            let cells = spec
                .cells
                .as_mut()
                .filter(|cells| cells.len() > CELLS_SHOWN);
            let cells_in_all = cells.map(|cells| {
                let all = cells.len();
                cells.truncate(CELLS_SHOWN);
                all
            });
            ShapeSummary {
                position,
                spec,
                cells_in_all,
                bounds: effect.bounds,
                changed_voxels: effect.changed_voxels,
            }
        })
        .collect()
}

/// `version` is the one to describe: without or with what is being dragged.
pub fn project(editor: &Editor, version: &Version, file: Option<PathBuf>) -> ProjectSummary {
    let project = &version.project;
    let grid = &version.built.grid;
    let mut used = [0; 256];
    grid.filled()
        .for_each(|(_, color)| used[usize::from(color)] += 1);
    let colors = project.palette.colors.iter().enumerate();
    ProjectSummary {
        name: project.name.clone(),
        file,
        unsaved_changes: editor.is_unsaved(),
        model: model(version),
        triangles: version.mesh().ok().map(|mesh| mesh.triangle_count()),
        undo_steps: editor.undo_steps(),
        redo_steps: editor.redo_steps(),
        points: project.points.clone(),
        palette: colors
            .map(|(position, color)| ColorSummary {
                color: color.clone(),
                index: position + 1,
                voxels: used[position + 1],
            })
            .collect(),
    }
}
