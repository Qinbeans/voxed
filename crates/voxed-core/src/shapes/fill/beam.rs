//! Lines with a rectangular section: a slanted box, sheared rather than turned.
//!
//! Every slice across the line's longest axis is the same rectangle, moved along by whole
//! cells. Turning a box instead would leave its sides and ends ragged.

use super::line::{brush_start, line_steps};
use crate::shapes::Cell;

/// The axis a line runs along the most; x before y before z when it is a tie.
fn longest(from: Cell, to: Cell) -> usize {
    let length = |axis: usize| (to[axis] - from[axis]).abs();
    (1..3).fold(0, |best, axis| {
        if length(axis) > length(best) {
            axis
        } else {
            best
        }
    })
}

/// How far a slice reaches along x, y and z: 1 along the line, and width and height across it.
pub fn beam_sides(from: Cell, to: Cell, [width, height]: [i32; 2]) -> [i32; 3] {
    match longest(from, to) {
        0 => [1, width, height],
        1 => [width, 1, height],
        _ => [width, height, 1],
    }
}

pub fn beam(from: Cell, to: Cell, thickness: [i32; 2], place: &mut dyn FnMut(Cell)) {
    let sides = beam_sides(from, to, thickness);
    let low = sides.map(brush_start);
    let steps = line_steps(from, to);
    for step in 0..=steps {
        let along = f64::from(step) / f64::from(steps.max(1));
        let start: Cell = std::array::from_fn(|i| {
            from[i] + (f64::from(to[i] - from[i]) * along).round() as i32 + low[i]
        });
        for x in 0..sides[0] {
            for y in 0..sides[1] {
                for z in 0..sides[2] {
                    place([start[0] + x, start[1] + y, start[2] + z]);
                }
            }
        }
    }
}
