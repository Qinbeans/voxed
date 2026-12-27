//! Projects described in numbers, for those who cannot see them.

use std::collections::BTreeMap;
use std::path::PathBuf;

use serde::Serialize;
use serde_json::{Map, Value, json};

use crate::document::{Marker, PaletteColor, Point, Pose, Seat};
use crate::editor::{Editor, Version};
use crate::mesh::Mesh;
use crate::shapes::ShapeSpec;
use crate::voxels::Bounds;

/// Painted cells listed for one shape.
const CELLS_SHOWN: usize = 48;

#[derive(Clone, Debug, Serialize)]
pub struct ModelSummary {
    /// Of all parts. Where parts overlap, both count.
    pub voxels: usize,
    /// `min` to `max`, with `max` just past the last cell. `None` for an empty model.
    pub bounds: Option<Bounds>,
    pub size: Option<[i32; 3]>,
    pub shapes: usize,
    /// Only when there are several.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voxels_by_part: Option<Map<String, Value>>,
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
    /// Place in its part's list; later shapes win.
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
    pub parts: Vec<PartPlace>,
    pub points: Vec<PointPlace>,
    pub poses: BTreeMap<String, Pose>,
    pub clips: Vec<ClipSummary>,
    pub palette: Vec<ColorSummary>,
}

/// A clip without its keys.
#[derive(Clone, Debug, Serialize)]
pub struct ClipSummary {
    pub name: String,
    pub duration: f64,
    #[serde(rename = "loop")]
    pub looping: bool,
    pub parts: Vec<String>,
    pub markers: Vec<Marker>,
}

/// A part and what it sits on. The parts' own listing says more.
#[derive(Clone, Debug, Serialize)]
pub struct PartPlace {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub on: Option<Seat>,
}

#[derive(Clone, Debug, Serialize)]
pub struct PointPlace {
    #[serde(flatten)]
    pub point: Point,
    pub part: String,
}

pub fn model(version: &Version) -> ModelSummary {
    let built = &version.built;
    let bounds = built.filled_bounds();
    let by_part = || {
        let parts = version.project.parts.iter().zip(&built.parts);
        parts
            .map(|(part, built)| (part.name.clone(), json!(built.grid.count())))
            .collect()
    };
    ModelSummary {
        voxels: built.count(),
        bounds,
        size: bounds.map(|bounds| bounds.size()),
        shapes: version.project.shapes().count(),
        voxels_by_part: (built.parts.len() > 1).then(by_part),
    }
}

pub fn effects(version: &Version) -> impl Iterator<Item = ShapeEffect> {
    let changed = version.built.parts.iter().flat_map(|part| &part.changed);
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
    let parts = &version.project.parts;
    let placed = parts.iter().flat_map(|part| {
        let shapes = part.shapes.iter().enumerate();
        shapes.map(move |(position, shape)| (part, position, shape))
    });
    placed
        .zip(effects(version))
        .map(|((part, position, shape), effect)| {
            let mut spec = ShapeSpec::from(shape.clone());
            // As it is given to add_shape.
            spec.part = (parts.len() > 1).then(|| part.name.clone());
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
    let mut used = [0; 256];
    let grids = version.built.parts.iter().map(|part| &part.grid);
    grids
        .flat_map(|grid| grid.filled())
        .for_each(|(_, color)| used[usize::from(color)] += 1);
    let colors = project.palette.colors.iter().enumerate();
    ProjectSummary {
        name: project.name.clone(),
        file,
        unsaved_changes: editor.is_unsaved(),
        model: model(version),
        triangles: version
            .meshes()
            .ok()
            .map(|meshes| meshes.iter().map(Mesh::triangle_count).sum()),
        undo_steps: editor.undo_steps(),
        redo_steps: editor.redo_steps(),
        parts: project
            .parts
            .iter()
            .map(|part| PartPlace {
                name: part.name.clone(),
                on: part.on.clone(),
            })
            .collect(),
        points: project
            .points()
            .map(|(part, point)| PointPlace {
                point: point.clone(),
                part: part.name.clone(),
            })
            .collect(),
        poses: project.poses.clone(),
        clips: project
            .clips
            .iter()
            .map(|(name, clip)| ClipSummary {
                name: name.clone(),
                duration: clip.duration,
                looping: clip.looping,
                parts: clip.tracks.keys().cloned().collect(),
                markers: clip.markers.clone(),
            })
            .collect(),
        palette: colors
            .map(|(position, color)| ColorSummary {
                color: color.clone(),
                index: position + 1,
                voxels: used[position + 1],
            })
            .collect(),
    }
}
