//! Shapes fitted into a block.

use crate::shapes::{Axis, Block, Cell, Direction};

/// Just over half a cell's diagonal, so that a tip never thins out to nothing.
const SMALLEST_RADIUS: f64 = 0.7072;

/// Every cell of a block whose offset from its corner passes `inside`.
pub fn block(block: Block, inside: impl Fn(Cell) -> bool, place: &mut dyn FnMut(Cell)) {
    let [width, depth, height] = block.size;
    for x in 0..width {
        for y in 0..depth {
            for z in 0..height {
                if inside([x, y, z]) {
                    place([block.at[0] + x, block.at[1] + y, block.at[2] + z]);
                }
            }
        }
    }
}

/// How far a cell's middle is from the middle of `size` along one axis, in cells.
fn from_middle(offset: i32, size: i32) -> f64 {
    f64::from(offset) + 0.5 - f64::from(size) / 2.0
}

/// The other two axes.
fn across(axis: usize) -> [usize; 2] {
    [(axis + 1) % 3, (axis + 2) % 3]
}

pub fn sphere(shape: Block, place: &mut dyn FnMut(Cell)) {
    let size = shape.size;
    let inside = |offset: Cell| {
        let far: f64 = (0..3)
            .map(|i| (from_middle(offset[i], size[i]) / (f64::from(size[i]) / 2.0)).powi(2))
            .sum();
        far <= 1.0
    };
    block(shape, inside, place);
}

/// Whether a cell is in the ellipse across `axis`, shrunk to `scale` of its full width.
fn in_ellipse(offset: Cell, size: Cell, axis: usize, scale: f64) -> bool {
    let far: f64 = across(axis)
        .iter()
        .map(|&i| {
            let radius = (f64::from(size[i]) / 2.0 * scale).max(SMALLEST_RADIUS);
            (from_middle(offset[i], size[i]) / radius).powi(2)
        })
        .sum();
    far <= 1.0
}

pub fn cylinder(shape: Block, axis: Axis, place: &mut dyn FnMut(Cell)) {
    let inside = |offset| in_ellipse(offset, shape.size, axis.index(), 1.0);
    block(shape, inside, place);
}

pub fn cone(shape: Block, direction: Direction, place: &mut dyn FnMut(Cell)) {
    let axis = direction.axis();
    let length = f64::from(shape.size[axis]);
    let inside = |offset| {
        // The base layer is full size, whatever the length.
        let up = f64::from(direction.depth(offset, shape.size));
        in_ellipse(offset, shape.size, axis, 1.0 - up / length)
    };
    block(shape, inside, place);
}

pub fn wedge(shape: Block, direction: Direction, flat: Direction, place: &mut dyn FnMut(Cell)) {
    let size = shape.size;
    let (length, height) = (size[direction.axis()], size[flat.axis()]);
    let inside = |offset| {
        let along = direction.depth(offset, size);
        let above = height - 1 - flat.depth(offset, size);
        // (along + 0.5) / length + (above + 0.5) / height <= 1, in whole numbers.
        (2 * along + 1) * height + (2 * above + 1) * length <= 2 * length * height
    };
    block(shape, inside, place);
}
