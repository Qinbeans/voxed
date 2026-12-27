//! Mirroring: a shape and its reflection, edited as one.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize, Serializer};

use super::Cell;
use crate::config::limits::MAX_COORDINATE;
use crate::error::{Error, Result};

/// Mirror planes, one per axis at most. Two axes make four copies, three make eight.
///
/// A plane sits **between** cells: cell n fills n to n+1, so a model that fills x from 0 to
/// 16 has its middle at x = 8. Use a half, such as 8.5, to mirror about the middle of a cell.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct Mirror {
    /// Also place a copy reflected left to right about the plane at this x.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        serialize_with = "whole"
    )]
    pub x: Option<f64>,
    /// Also place a copy reflected front to back about the plane at this y.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        serialize_with = "whole"
    )]
    pub y: Option<f64>,
    /// Also place a copy reflected top to bottom about the plane at this z.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        serialize_with = "whole"
    )]
    pub z: Option<f64>,
}

impl Mirror {
    pub fn planes(&self) -> [Option<f64>; 3] {
        [self.x, self.y, self.z]
    }

    pub fn is_none(&self) -> bool {
        self.planes().iter().all(Option::is_none)
    }

    /// The original and every reflection of it.
    pub fn copies(&self) -> Vec<Reflection> {
        let mut copies = vec![Reflection::default()];
        for (axis, plane) in self.planes().into_iter().enumerate() {
            let Some(plane) = plane else { continue };
            let reflected = copies.clone().into_iter().map(|mut copy| {
                // Cell n's middle is n + 0.5, and lands on 2 * plane - (n + 0.5).
                copy.sums[axis] = Some((plane * 2.0) as i32 - 1);
                copy
            });
            copies.extend(reflected.collect::<Vec<_>>());
        }
        copies
    }

    pub fn move_by(&mut self, by: Cell) {
        let planes = [&mut self.x, &mut self.y, &mut self.z];
        for (plane, by) in planes.into_iter().zip(by) {
            if let Some(plane) = plane {
                *plane += f64::from(by);
            }
        }
    }

    pub fn check(&self) -> Result<()> {
        for (axis, plane) in ["x", "y", "z"].into_iter().zip(self.planes()) {
            let Some(plane) = plane else { continue };
            let limit = f64::from(MAX_COORDINATE);
            if (plane * 2.0).fract() != 0.0 || plane.abs() > limit {
                return Err(Error::invalid(format!(
                    "mirror {axis} = {plane} is not allowed: use a whole number (between two \
                     cells) or a half (the middle of a cell), from -{MAX_COORDINATE} to \
                     {MAX_COORDINATE}"
                )));
            }
        }
        Ok(())
    }
}

/// Write 8 rather than 8.0, as somebody would type it.
fn whole<S: Serializer>(plane: &Option<f64>, serializer: S) -> Result<S::Ok, S::Error> {
    match plane {
        Some(plane) if plane.fract() == 0.0 => serializer.serialize_i64(*plane as i64),
        _ => plane.serialize(serializer),
    }
}

/// Where one copy's cells go: on a reflected axis, a cell and its image add up to `sums`.
#[derive(Clone, Copy, Debug, Default)]
pub struct Reflection {
    sums: [Option<i32>; 3],
}

impl Reflection {
    pub fn apply(&self, cell: Cell) -> Cell {
        std::array::from_fn(|axis| match self.sums[axis] {
            Some(sum) => sum - cell[axis],
            None => cell[axis],
        })
    }
}
