//! Poses: named ways for the parts to stand, such as a stock folded.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::config::limits::MAX_COORDINATE;
use crate::error::{Error, Result};

/// By part. Parts that are not named stay as they are, on top of what they sit on.
pub type Pose = BTreeMap<String, Stand>;

/// How a part stands, compared with how it is modelled. What sits on it follows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct Stand {
    /// Degrees about the x, y and z axis, in that order, around the part's joint. Positive is
    /// counter-clockwise when the axis points at you: [0, 0, 90] turns +x towards +y.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub turn: [f64; 3],
    /// Then this many voxels along x, y and z.
    #[serde(default, rename = "move", skip_serializing_if = "is_zero")]
    pub shift: [f64; 3],
}

fn is_zero(values: &[f64; 3]) -> bool {
    *values == [0.0; 3]
}

impl Stand {
    pub fn check(&self) -> Result<()> {
        if !self.turn.iter().all(|n| n.abs() <= 360.0) {
            return Err(Error::invalid(format!(
                "turn {:?} is not allowed: use degrees about x, y and z, from -360 to 360",
                self.turn
            )));
        }
        let limit = f64::from(MAX_COORDINATE);
        if !self.shift.iter().all(|n| n.abs() <= limit) {
            return Err(Error::invalid(format!(
                "move {:?} is not allowed: use voxels along x, y and z, from -{limit} to {limit}",
                self.shift
            )));
        }
        Ok(())
    }
}
