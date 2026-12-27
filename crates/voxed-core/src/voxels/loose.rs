//! Voxels that hang in the air: pieces of a grid that no face joins.

use super::{Bounds, VoxelGrid};

/// Voxels that are joined to each other by their faces, and to no others.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Piece {
    pub voxels: usize,
    pub bounds: Bounds,
}

/// The pieces of a grid, the largest first. Edges and corners do not join.
pub fn pieces(grid: &VoxelGrid) -> Vec<Piece> {
    let mut seen = VoxelGrid::new(grid.bounds());
    let mut next = Vec::new();
    let mut pieces = Vec::new();
    for (start, _) in grid.filled() {
        if seen.get(start) != 0 {
            continue;
        }
        let mut piece = Piece {
            voxels: 0,
            bounds: Bounds::of_cell(start),
        };
        next.push(start);
        if let Some(mark) = seen.get_mut(start) {
            *mark = 1;
        }
        while let Some(cell) = next.pop() {
            piece.voxels += 1;
            piece.bounds = piece.bounds.union(Bounds::of_cell(cell));
            for side in 0..6 {
                let mut other = cell;
                other[side / 2] += if side % 2 == 0 { 1 } else { -1 };
                if grid.get(other) == 0 {
                    continue;
                }
                if let Some(mark) = seen.get_mut(other).filter(|mark| **mark == 0) {
                    *mark = 1;
                    next.push(other);
                }
            }
        }
        pieces.push(piece);
    }
    // Stable, so pieces of one size stay in the order of the grid.
    pieces.sort_by_key(|piece| std::cmp::Reverse(piece.voxels));
    pieces
}
