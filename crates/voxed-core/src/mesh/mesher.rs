//! Greedy meshing: neighbouring faces that look the same become one rectangle.

use super::{FACES, Face};
use crate::config::limits::MAX_QUADS;
use crate::error::{Error, Result};
use crate::shapes::Cell;
use crate::voxels::VoxelGrid;

/// Corners along (u, v), in order around the rectangle.
const CORNERS: [[i32; 2]; 4] = [[0, 0], [1, 0], [1, 1], [0, 1]];

/// One rectangle, in the project's coordinates.
#[derive(Clone, Debug, PartialEq)]
pub struct Quad {
    /// Counter-clockwise from outside.
    pub corners: [Cell; 4],
    /// Which of [`FACES`] it is.
    pub face: u8,
    /// Palette index.
    pub color: u8,
    /// How open each corner is to the air: 0 tucked into a corner, 3 free.
    pub light: [u8; 4],
}

impl Quad {
    /// Corners of its two triangles, cut along the diagonal that bends the shading the least.
    pub fn triangles(&self) -> [[usize; 3]; 2] {
        let [a, b, c, d] = self.light;
        if a + c >= b + d {
            [[0, 1, 2], [0, 2, 3]]
        } else {
            [[1, 2, 3], [1, 3, 0]]
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mesh {
    pub quads: Vec<Quad>,
}

impl Mesh {
    pub fn triangle_count(&self) -> usize {
        self.quads.len() * 2
    }
}

/// What a face looks like: faces merge only when all of it is equal.
type Look = Option<(u8, [u8; 4])>;

pub fn mesh(grid: &VoxelGrid) -> Result<Mesh> {
    mesh_within(grid, MAX_QUADS)
}

/// One mesh for each grid, with the limit on all of them together.
pub fn meshes<'a>(grids: impl IntoIterator<Item = &'a VoxelGrid>) -> Result<Vec<Mesh>> {
    let mut left = MAX_QUADS;
    let meshes = grids.into_iter().map(|grid| {
        let mesh = mesh_within(grid, left)?;
        left -= mesh.quads.len();
        Ok(mesh)
    });
    meshes.collect()
}

fn mesh_within(grid: &VoxelGrid, most: usize) -> Result<Mesh> {
    let mut mesh = Mesh::default();
    for (index, face) in FACES.iter().enumerate() {
        for slice in 0..grid.bounds().size()[face.axis] {
            collect(grid, index, slice, &mut mesh.quads);
            if mesh.quads.len() > most {
                return Err(Error::too_large(format!(
                    "the model's surface needs more than {MAX_QUADS} rectangles; make it \
                     smaller or less broken up"
                )));
            }
        }
    }
    Ok(mesh)
}

/// The merged faces of one slice across the grid.
fn collect(grid: &VoxelGrid, index: usize, slice: i32, out: &mut Vec<Quad>) {
    let face = &FACES[index];
    let bounds = grid.bounds();
    let (size, min) = (bounds.size(), bounds.min);
    let (us, vs) = (size[face.u] as usize, size[face.v] as usize);
    let cell_at = |u: usize, v: usize| {
        let mut cell = min;
        cell[face.axis] += slice;
        cell[face.u] += u as i32;
        cell[face.v] += v as i32;
        cell
    };

    let mut looks: Vec<Look> = Vec::with_capacity(us * vs);
    for u in 0..us {
        for v in 0..vs {
            looks.push(look(grid, face, cell_at(u, v)));
        }
    }
    for u in 0..us {
        for v in 0..vs {
            let Some((color, light)) = looks[u * vs + v] else {
                continue;
            };
            let same = |u: usize, v: usize| looks[u * vs + v] == Some((color, light));
            let height = (v..vs).take_while(|v| same(u, *v)).count();
            let width = (u..us)
                .take_while(|u| (v..v + height).all(|v| same(*u, v)))
                .count();
            for u in u..u + width {
                looks[u * vs + v..u * vs + v + height].fill(None);
            }
            let mut base = cell_at(u, v);
            base[face.axis] += i32::from(face.positive);
            out.push(Quad {
                corners: CORNERS.map(|[du, dv]| {
                    let mut corner = base;
                    corner[face.u] += du * width as i32;
                    corner[face.v] += dv * height as i32;
                    corner
                }),
                face: index as u8,
                color,
                light,
            });
        }
    }
}

fn look(grid: &VoxelGrid, face: &Face, cell: Cell) -> Look {
    let color = grid.get(cell);
    if color == 0 {
        return None;
    }
    let mut open = cell;
    open[face.axis] += if face.positive { 1 } else { -1 };
    if grid.get(open) != 0 {
        return None;
    }
    let filled = |du: i32, dv: i32| {
        let mut at = open;
        at[face.u] += du;
        at[face.v] += dv;
        u8::from(grid.get(at) != 0)
    };
    let light = CORNERS.map(|corner| {
        let [du, dv] = corner.map(|n| n * 2 - 1);
        match (filled(du, 0), filled(0, dv)) {
            (1, 1) => 0,
            (one, other) => 3 - one - other - filled(du, dv),
        }
    });
    Some((color, light))
}
