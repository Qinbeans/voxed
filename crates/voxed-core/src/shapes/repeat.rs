//! Repeating: one shape placed several times in a row, edited as one.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::Cell;
use crate::config::limits::{MAX_COORDINATE, MAX_EXTENT};
use crate::error::{Error, Result};

/// The row is made first, and mirroring then reflects all of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct Repeat {
    /// How many in all, the first included: 1 to 255.
    pub count: i32,
    /// From each to the next, as [x, y, z].
    pub step: Cell,
}

impl Default for Repeat {
    fn default() -> Self {
        Self {
            count: 1,
            step: [0; 3],
        }
    }
}

impl Repeat {
    pub fn is_none(&self) -> bool {
        self.count == 1
    }

    pub fn offsets(self) -> impl Iterator<Item = Cell> {
        (0..self.count).map(move |number| self.step.map(|n| n * number))
    }

    pub fn check(&self) -> Result<()> {
        if !(1..=MAX_EXTENT).contains(&self.count) {
            return Err(Error::invalid(format!(
                "repeat count {} is not allowed: use 1 to {MAX_EXTENT}, the first included",
                self.count
            )));
        }
        let far = |n: &i32| !(-MAX_COORDINATE..=MAX_COORDINATE).contains(n);
        if self.step.iter().any(far) || (self.count > 1 && self.step == [0; 3]) {
            return Err(Error::invalid(format!(
                "repeat step {:?} is not allowed: use [x, y, z] from -{MAX_COORDINATE} to \
                 {MAX_COORDINATE}, not all 0",
                self.step
            )));
        }
        Ok(())
    }
}
