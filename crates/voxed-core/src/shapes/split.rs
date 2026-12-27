//! Cutting a shape in two that together are the same as before.

use super::{Axis, Block, Cell, Geometry, Repeat, Shape};
use crate::error::{Error, Result};

impl Shape {
    /// The piece below a plane and the piece above it. The plane lies between cells, as a
    /// mirror's does: 90 is between cells 89 and 90.
    pub fn split(&self, axis: Axis, at: i32) -> Result<(Self, Self)> {
        let index = axis.index();
        let name = ["x", "y", "z"][index];
        if self.mirror.planes()[index].is_some() {
            return Err(Error::invalid(format!(
                "it is mirrored along {name}, so a cut there would cut its reflection too: turn \
                 that mirror off first and add the other half as a shape of its own"
            )));
        }
        let first = self.geometry.bounds();
        let (low, high) = (first.min[index], first.max[index]);
        let step = self.repeat.step[index];
        if !self.repeat.is_none() && step != 0 {
            return self.split_row(index, at, low, high);
        }
        if at <= low || at >= high {
            return Err(outside(name, at, low, high));
        }
        let (below, above) = halves(&self.geometry, index, at).ok_or_else(|| {
            Error::invalid(format!(
                "this kind of shape cannot be cut along {name}: its halves would be other shapes. \
                 Boxes can be cut along any axis, a cylinder across its length, and a wedge along \
                 the axis on which it stays the same. For others, put a copy in each part and cut \
                 off what is too much"
            ))
        })?;
        let piece = |geometry| Self {
            geometry,
            ..self.clone()
        };
        Ok((piece(below), piece(above)))
    }

    /// The plane must go between two of the row's copies.
    fn split_row(&self, axis: usize, at: i32, low: i32, high: i32) -> Result<(Self, Self)> {
        let name = ["x", "y", "z"][axis];
        let starts = self.repeat.offsets().map(|offset| offset[axis]);
        let (mut below, mut above) = (0, 0);
        for start in starts {
            if high + start <= at {
                below += 1;
            } else if low + start >= at {
                above += 1;
            } else {
                return Err(Error::invalid(format!(
                    "it is a row along {name}, and {at} goes through one of its copies: choose a \
                     place between two of them, or make that copy a shape of its own first"
                )));
            }
        }
        if below == 0 || above == 0 {
            let row = self.repeat.offsets().last().map_or(0, |last| last[axis]);
            return Err(outside(name, at, low + row.min(0), high + row.max(0)));
        }
        let forwards = self.repeat.step[axis] > 0;
        let near = if forwards { below } else { above };
        let mut start = self.clone();
        start.repeat = shorter(self.repeat, near);
        let mut rest = self.clone();
        rest.repeat = shorter(self.repeat, self.repeat.count - near);
        rest.geometry.move_by(self.repeat.step.map(|n| n * near));
        Ok(if forwards {
            (start, rest)
        } else {
            (rest, start)
        })
    }
}

fn shorter(repeat: Repeat, count: i32) -> Repeat {
    match count {
        1 => Repeat::default(),
        _ => Repeat { count, ..repeat },
    }
}

fn outside(name: &str, at: i32, low: i32, high: i32) -> Error {
    Error::invalid(match high - low {
        1 => format!("it is one cell along {name}, so it cannot be cut there"),
        _ => format!(
            "{name} = {at} does not go through it: it covers {low} to {high}, so use {} to {}",
            low + 1,
            high - 1
        ),
    })
}

/// `None` when the halves are not shapes of a kind there is.
fn halves(geometry: &Geometry, axis: usize, at: i32) -> Option<(Geometry, Geometry)> {
    let cut = |block: Block| {
        let (mut below, mut above) = (block, block);
        below.size[axis] = at - block.at[axis];
        above.at[axis] = at;
        above.size[axis] = block.size[axis] - below.size[axis];
        (below, above)
    };
    match geometry {
        Geometry::Box(block) => {
            let (below, above) = cut(*block);
            Some((Geometry::Box(below), Geometry::Box(above)))
        }
        Geometry::Cylinder { block, axis: along } if along.index() == axis => {
            let (below, above) = cut(*block);
            let piece = |block| Geometry::Cylinder {
                block,
                axis: *along,
            };
            Some((piece(below), piece(above)))
        }
        Geometry::Wedge {
            block,
            direction,
            flat,
        } if direction.axis() != axis && flat.axis() != axis => {
            let (below, above) = cut(*block);
            let piece = |block| Geometry::Wedge {
                block,
                direction: *direction,
                flat: *flat,
            };
            Some((piece(below), piece(above)))
        }
        Geometry::Voxels { cells } => {
            let (below, above): (Vec<Cell>, Vec<Cell>) =
                cells.iter().partition(|cell| cell[axis] < at);
            let piece = |cells| Geometry::Voxels { cells };
            Some((piece(below), piece(above)))
        }
        _ => None,
    }
}
