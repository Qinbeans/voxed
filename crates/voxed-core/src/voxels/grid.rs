//! A dense block of voxels that can start anywhere.

use super::Bounds;
use crate::shapes::Cell;

/// Each cell holds a palette index, or 0 for empty.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VoxelGrid {
    bounds: Bounds,
    cells: Vec<u8>,
}

impl VoxelGrid {
    pub fn new(bounds: Bounds) -> Self {
        Self {
            bounds,
            cells: vec![0; bounds.volume() as usize],
        }
    }

    pub fn bounds(&self) -> Bounds {
        self.bounds
    }

    #[inline]
    fn index(&self, cell: Cell) -> Option<usize> {
        let Bounds { min, max } = self.bounds;
        let inside = (0..3).all(|i| cell[i] >= min[i] && cell[i] < max[i]);
        inside.then(|| {
            let [x, y, z]: [usize; 3] = std::array::from_fn(|i| (cell[i] - min[i]) as usize);
            let [_, depth, height] = self.bounds.size().map(|n| n as usize);
            (x * depth + y) * height + z
        })
    }

    /// The palette index in a cell; empty outside the grid.
    #[inline]
    pub fn get(&self, cell: Cell) -> u8 {
        self.index(cell).map_or(0, |index| self.cells[index])
    }

    #[inline]
    pub fn get_mut(&mut self, cell: Cell) -> Option<&mut u8> {
        self.index(cell).map(|index| &mut self.cells[index])
    }

    /// Every filled cell and its palette index, by x, then y, then z.
    pub fn filled(&self) -> impl Iterator<Item = (Cell, u8)> {
        let min = self.bounds.min;
        let [_, depth, height] = self.bounds.size().map(|n| n as usize);
        let filled = self
            .cells
            .iter()
            .enumerate()
            .filter(|(_, color)| **color != 0);
        filled.map(move |(index, color)| {
            let offset = [
                index / height / depth,
                index / height % depth,
                index % height,
            ];
            (std::array::from_fn(|i| min[i] + offset[i] as i32), *color)
        })
    }

    pub fn count(&self) -> usize {
        self.cells.iter().filter(|color| **color != 0).count()
    }

    /// The box around the filled cells, or `None` when there are none.
    pub fn filled_bounds(&self) -> Option<Bounds> {
        self.filled()
            .map(|(cell, _)| Bounds::of_cell(cell))
            .reduce(Bounds::union)
    }
}
