//! Lines: a round brush moved from one cell to another.

use crate::shapes::Cell;

/// Where a brush starts, relative to the cell it is centred on. An even brush has no middle
/// cell and reaches one further up than down.
pub fn brush_start(thickness: i32) -> i32 {
    -((thickness - 1) / 2)
}

pub fn line_steps(from: Cell, to: Cell) -> i32 {
    (0..3).map(|i| (to[i] - from[i]).abs()).max().unwrap_or(0)
}

pub fn line(from: Cell, to: Cell, thickness: i32, place: &mut dyn FnMut(Cell)) {
    let brush = brush(thickness);
    let steps = line_steps(from, to);
    for step in 0..=steps {
        let along = f64::from(step) / f64::from(steps.max(1));
        let middle: Cell =
            std::array::from_fn(|i| from[i] + (f64::from(to[i] - from[i]) * along).round() as i32);
        for offset in &brush {
            place(std::array::from_fn(|i| middle[i] + offset[i]));
        }
    }
}

fn brush(thickness: i32) -> Vec<Cell> {
    let start = brush_start(thickness);
    let radius = f64::from(thickness) / 2.0;
    let centre = f64::from(start) + radius;
    let range = start..start + thickness;
    let mut cells = Vec::new();
    for x in range.clone() {
        for y in range.clone() {
            for z in range.clone() {
                let far: f64 = [x, y, z]
                    .iter()
                    .map(|n| (f64::from(*n) + 0.5 - centre).powi(2))
                    .sum();
                if far <= radius * radius {
                    cells.push([x, y, z]);
                }
            }
        }
    }
    cells
}
