//! Meshes as the bytes a graphics card wants, for the window.

use super::{FACES, Mesh, OPENNESS};
use crate::document::Palette;

/// Little-endian, each part following the last:
///
/// 1. `u32` number of vertices, `u32` number of indices, `u32` number of parts
/// 2. positions, 3 x `f32` a vertex, in the project's coordinates (z up)
/// 3. colours, 4 x `u8` a vertex, with the same shading baked in as in captures
/// 4. indices, `u32`, three a triangle, counter-clockwise from outside
/// 5. how many of the indices belong to each part, `u32`, in their order
pub fn to_buffers(meshes: &[Mesh], palette: &Palette) -> Vec<u8> {
    let quads = || meshes.iter().flat_map(|mesh| &mesh.quads);
    let count: usize = meshes.iter().map(|mesh| mesh.quads.len()).sum();
    let (vertices, indices) = (count * 4, count * 6);
    let mut out = Vec::with_capacity(12 + vertices * 16 + indices * 4 + meshes.len() * 4);
    out.extend((vertices as u32).to_le_bytes());
    out.extend((indices as u32).to_le_bytes());
    out.extend((meshes.len() as u32).to_le_bytes());
    for corner in quads().flat_map(|quad| quad.corners) {
        out.extend(corner.iter().flat_map(|n| (*n as f32).to_le_bytes()));
    }
    for quad in quads() {
        let color = palette.rgb(quad.color);
        let shade = FACES[usize::from(quad.face)].shade;
        for light in quad.light {
            let bright = shade * OPENNESS[usize::from(light)];
            out.extend(color.map(|channel| (f32::from(channel) * bright).round() as u8));
            out.push(255);
        }
    }
    for (index, quad) in quads().enumerate() {
        let corners = quad.triangles().concat().into_iter();
        out.extend(corners.flat_map(|corner| ((index * 4 + corner) as u32).to_le_bytes()));
    }
    let each = meshes.iter().map(|mesh| mesh.quads.len() as u32 * 6);
    out.extend(each.flat_map(u32::to_le_bytes));
    out
}
