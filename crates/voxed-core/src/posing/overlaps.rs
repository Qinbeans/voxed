//! Parts that are in the same place.

use serde::Serialize;

use super::Placement;
use crate::config::limits::MAX_COMPARED;
use crate::voxels::{Bounds, VoxelGrid};

/// Rounding, in voxels.
const SLACK: f64 = 1e-6;

/// Cells two parts share.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Overlap {
    pub parts: [String; 2],
    pub cells: usize,
    /// Where, in the pose.
    pub bounds: Bounds,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Overlaps {
    pub found: Vec<Overlap>,
    /// Whether every pair was looked at. Very large parts that are all in one place take too
    /// long.
    pub complete: bool,
}

/// One part to compare.
pub struct Placed<'a> {
    pub name: &'a str,
    pub grid: &'a VoxelGrid,
    pub placement: Placement,
}

/// Counts the cells of the smaller part whose middle is inside a cell of the other one: exact
/// where parts are turned by quarters, and close otherwise.
pub fn overlaps<'a>(parts: impl IntoIterator<Item = Placed<'a>>) -> Overlaps {
    let parts: Vec<(Placed, Bounds, Bounds)> = parts
        .into_iter()
        .filter_map(|part| {
            let bounds = part.grid.filled_bounds()?;
            let reach = part.placement.bounds(&bounds);
            Some((part, bounds, reach))
        })
        .collect();
    let mut found = Vec::new();
    let mut left = MAX_COMPARED;
    for (number, one) in parts.iter().enumerate() {
        for other in &parts[number + 1..] {
            let Some(shared) = one.2.intersection(other.2) else {
                continue;
            };
            let (small, large) = if one.1.volume() <= other.1.volume() {
                (one, other)
            } else {
                (other, one)
            };
            // The part of the small one that can be in the shared box.
            let within = small.0.placement.inverse().bounds(&shared);
            let Some(within) = within.intersection(small.1) else {
                continue;
            };
            let Some(rest) = left.checked_sub(within.volume()) else {
                return Overlaps {
                    found,
                    complete: false,
                };
            };
            left = rest;
            if let Some((cells, bounds)) = compare(&small.0, &large.0, within) {
                found.push(Overlap {
                    parts: [one.0.name.to_owned(), other.0.name.to_owned()],
                    cells,
                    bounds,
                });
            }
        }
    }
    Overlaps {
        found,
        complete: true,
    }
}

fn compare(small: &Placed, large: &Placed, within: Bounds) -> Option<(usize, Bounds)> {
    let into_large = large.placement.inverse();
    let mut cells = 0;
    let mut place: Option<Bounds> = None;
    for cell in within.cells().filter(|cell| small.grid.get(*cell) != 0) {
        let middle = small.placement.position(cell.map(|n| f64::from(n) + 0.5));
        if !fills(large.grid, into_large.position(middle)) {
            continue;
        }
        cells += 1;
        let here = Bounds::of_cell(middle.map(|n| (n + SLACK).floor() as i32));
        place = Some(place.map_or(here, |place| place.union(here)));
    }
    place.map(|place| (cells, place))
}

/// Whether there is a voxel at a position. On the border between cells, either counts: half of
/// what is there is in each.
fn fills(grid: &VoxelGrid, position: [f64; 3]) -> bool {
    let [low, high] = [-SLACK, SLACK].map(|slack| position.map(|n| (n + slack).floor() as i32));
    if low == high {
        return grid.get(low) != 0;
    }
    (0..8).any(|corner| grid.get(std::array::from_fn(|i| [low, high][corner >> i & 1][i])) != 0)
}
