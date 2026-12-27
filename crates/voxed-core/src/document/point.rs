//! Named places on a model that the game needs to find: a grip, a muzzle, a sight.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::check_name;
use crate::config::limits::MAX_COORDINATE;
use crate::error::{Error, Result};

/// A place, not a cell: cell n fills n to n+1, so its middle is n + 0.5.
pub type Position = [f64; 3];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Point {
    /// What the game calls it, such as "grip" or "muzzle".
    pub name: String,
    /// [x, y, z], in whole numbers (between cells) or halves (the middle of a cell).
    pub position: Position,
}

impl Point {
    pub fn check(&self) -> Result<()> {
        check_name("point", &self.name)?;
        check_position(self.position)
            .map_err(|error| error.within(format!("point {:?}", self.name)))
    }
}

pub fn check_position(position: Position) -> Result<()> {
    let limit = f64::from(MAX_COORDINATE);
    let fits = |n: &f64| (n * 2.0).fract() == 0.0 && n.abs() <= limit;
    if position.iter().all(fits) {
        return Ok(());
    }
    Err(Error::invalid(format!(
        "position {position:?} is not allowed: use whole numbers (between cells) or halves (the \
         middle of a cell), from -{MAX_COORDINATE} to {MAX_COORDINATE}"
    )))
}
