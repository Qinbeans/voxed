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

    /// The cells that positions reach into, or `None` without any. Rounding does not add a
    /// cell.
    pub fn around(positions: impl IntoIterator<Item = [f64; 3]>) -> Option<Self> {
        const SLACK: f64 = 1e-6;
        let extremes = positions
            .into_iter()
            .map(|position| (position, position))
            .reduce(|(low, high), (position, _)| {
                (
                    std::array::from_fn(|i| low[i].min(position[i])),
                    std::array::from_fn(|i| high[i].max(position[i])),
                )
            });
        extremes.map(|(low, high)| Self {
            min: low.map(|n| (n + SLACK).floor() as i32),
            max: high.map(|n| (n - SLACK).ceil() as i32),
        })
    }

    /// The box in both, or `None` when they do not share a cell.
    pub fn intersection(self, other: Self) -> Option<Self> {
        let both = Self {
            min: std::array::from_fn(|i| self.min[i].max(other.min[i])),
            max: std::array::from_fn(|i| self.max[i].min(other.max[i])),
        };
        both.size().iter().all(|side| *side > 0).then_some(both)
    }

    pub fn cells(self) -> impl Iterator<Item = Cell> {
        let Self { min, max } = self;
        (min[0]..max[0]).flat_map(move |x| {
            (min[1]..max[1]).flat_map(move |y| (min[2]..max[2]).map(move |z| [x, y, z]))
        })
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
