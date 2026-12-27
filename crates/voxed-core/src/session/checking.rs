//! A short account of what is wrong or wasteful in a model, and how large it is.

use serde::Serialize;

use crate::editor::Version;
use crate::error::{Error, Result};
use crate::mesh::Mesh;
use crate::voxels::{Bounds, pieces};

/// The size of a voxel of Backup's guns, for when nobody says.
pub const VOXEL_METRES: f64 = 0.0025;

/// Loose pieces listed; the rest are only counted.
const PIECES_SHOWN: usize = 12;

#[derive(Clone, Debug, Serialize)]
pub struct Check {
    /// As modelled, in voxels. `None` without voxels.
    pub size: Option<[i32; 3]>,
    pub metres: Option<[f64; 3]>,
    /// The side of one voxel, which `metres` is worked out with.
    pub voxel_metres: f64,
    pub voxels: usize,
    /// As meshed for drawing. `None` when the model is too broken up to mesh.
    pub triangles: Option<usize>,
    /// Only when there are several.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub parts: Vec<CheckedPart>,
    /// Voxels that no face joins to the largest piece of their part.
    pub loose_voxels: usize,
    /// Those pieces, part by part and the largest first.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub loose: Vec<Loose>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub more_loose_pieces: Option<usize>,
    /// Palette colours that no voxel of the whole project has.
    pub unused_colors: Vec<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct CheckedPart {
    pub name: String,
    pub size: Option<[i32; 3]>,
    pub voxels: usize,
    pub triangles: Option<usize>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Loose {
    pub part: String,
    pub voxels: usize,
    pub bounds: Bounds,
}

/// The whole model, or one part without what sits on it.
pub fn check(version: &Version, part: Option<&str>, voxel_metres: Option<f64>) -> Result<Check> {
    let voxel_metres = voxel_metres.unwrap_or(VOXEL_METRES);
    if !(voxel_metres > 0.0 && voxel_metres <= 100.0) {
        return Err(Error::invalid(format!(
            "voxel_metres is the side of one voxel in metres, such as {VOXEL_METRES}, not \
             {voxel_metres}"
        )));
    }
    let project = &version.project;
    let numbers = match part {
        Some(name) => vec![project.part_index(name)?],
        None => (0..project.parts.len()).collect(),
    };
    let meshes = version.meshes().ok();

    let mut parts = Vec::new();
    let mut loose = Vec::new();
    let mut around: Option<Bounds> = None;
    for number in numbers {
        let name = &project.parts[number].name;
        let grid = &version.built.parts[number].grid;
        let bounds = grid.filled_bounds();
        around = match (around, bounds) {
            (Some(one), Some(other)) => Some(one.union(other)),
            (one, other) => one.or(other),
        };
        parts.push(CheckedPart {
            name: name.clone(),
            size: bounds.map(|bounds| bounds.size()),
            voxels: grid.count(),
            triangles: meshes
                .as_ref()
                .map(|meshes| Mesh::triangle_count(&meshes[number])),
        });
        loose.extend(pieces(grid).into_iter().skip(1).map(|piece| Loose {
            part: name.clone(),
            voxels: piece.voxels,
            bounds: piece.bounds,
        }));
    }

    let mut used = [false; 256];
    let grids = version.built.parts.iter().map(|part| &part.grid);
    grids
        .flat_map(|grid| grid.filled())
        .for_each(|(_, color)| used[usize::from(color)] = true);
    let unused = project.palette.names().zip(&used[1..]);
    let unused = unused.filter(|(_, used)| !**used);

    let size = around.map(|bounds| bounds.size());
    let loose_voxels = loose.iter().map(|piece| piece.voxels).sum();
    let more = loose.len().saturating_sub(PIECES_SHOWN);
    loose.truncate(PIECES_SHOWN);
    Ok(Check {
        size,
        // To a thousandth of a millimetre, or the numbers trail off.
        metres: size
            .map(|size| size.map(|side| (f64::from(side) * voxel_metres * 1e6).round() / 1e6)),
        voxel_metres,
        voxels: parts.iter().map(|part| part.voxels).sum(),
        triangles: parts.iter().map(|part| part.triangles).sum(),
        parts: if parts.len() > 1 { parts } else { Vec::new() },
        loose_voxels,
        loose,
        more_loose_pieces: (more > 0).then_some(more),
        unused_colors: unused.map(|(name, _)| name.to_owned()).collect(),
    })
}
