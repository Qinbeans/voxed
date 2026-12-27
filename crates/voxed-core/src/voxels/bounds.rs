//! A box of cells.

use serde::Serialize;

use crate::shapes::{Cell, Reflection};

/// From `min` up to but not including `max`, so `max - min` is the size.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Bounds {
    pub min: Cell,
    pub max: Cell,
}

impl Bounds {
    pub fn of_cell(cell: Cell) -> Self {
        Self {
            min: cell,
            max: cell.map(|n| n + 1),
        }
    }

    pub fn size(&self) -> [i32; 3] {
        std::array::from_fn(|i| self.max[i] - self.min[i])
    }

    pub fn volume(&self) -> u64 {
        self.size().iter().map(|n| (*n).max(0) as u64).product()
    }

    pub fn union(self, other: Self) -> Self {
        Self {
            min: std::array::from_fn(|i| self.min[i].min(other.min[i])),
            max: std::array::from_fn(|i| self.max[i].max(other.max[i])),
        }
    }

    pub fn moved(self, by: Cell) -> Self {
        let shift = |corner: Cell| std::array::from_fn(|i| corner[i] + by[i]);
        Self {
            min: shift(self.min),
            max: shift(self.max),
        }
    }

    pub fn reflected(&self, copy: &Reflection) -> Self {
        let first = Self::of_cell(copy.apply(self.min));
        first.union(Self::of_cell(copy.apply(self.max.map(|n| n - 1))))
    }

    /// The point in the middle, which may lie between cells.
    pub fn middle(&self) -> [f64; 3] {
        std::array::from_fn(|i| f64::from(self.min[i] + self.max[i]) / 2.0)
    }
}
