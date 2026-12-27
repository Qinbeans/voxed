//! Wear: some of a shape's cells take one of a few other colours. Which ones follows from the
//! cell's place and a seed, so it is the same every time.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::Cell;
use crate::config::limits::{MAX_GRAIN, MAX_WEATHER_COLORS};
use crate::error::{Error, Result};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, default)]
#[schemars(inline)]
pub struct Weather {
    /// Names of 1 to 8 palette colours to mix in. A name given twice comes up twice as often.
    pub colors: Vec<String>,
    /// The share of the cells that take one of them, 0 to 1. Default 0.25.
    pub amount: f64,
    /// Another number gives another pattern. Default 0.
    pub seed: u32,
    /// The side of the patches in voxels, 1 to 16. Default 1. Larger patches look less like
    /// noise and need far fewer triangles.
    pub grain: i32,
}

impl Default for Weather {
    fn default() -> Self {
        Self {
            colors: Vec::new(),
            amount: 0.25,
            seed: 0,
            grain: 1,
        }
    }
}

impl Weather {
    pub fn is_none(&self) -> bool {
        self.colors.is_empty()
    }

    /// Which of `colors` a cell takes, or `None` when it keeps the shape's colour. It depends on
    /// the place and not on the shape, so neighbours with the same settings match at the seam.
    pub fn pick(&self, cell: Cell) -> Option<usize> {
        if self.is_none() {
            return None;
        }
        let patch = cell.map(|n| n.div_euclid(self.grain));
        let hash = patch
            .into_iter()
            .fold(mix(u64::from(self.seed)), |hash, n| {
                mix(hash ^ u64::from(n as u32))
            });
        // The top half says whether, the bottom half which.
        let worn = ((hash >> 32) as f64) < self.amount * f64::from(u32::MAX);
        worn.then(|| (hash & u64::from(u32::MAX)) as usize % self.colors.len())
    }

    pub fn check(&self) -> Result<()> {
        if self.colors.len() > MAX_WEATHER_COLORS {
            return Err(Error::too_large(format!(
                "weather mixes in at most {MAX_WEATHER_COLORS} colors, not {}",
                self.colors.len()
            )));
        }
        if !(0.0..=1.0).contains(&self.amount) {
            return Err(Error::invalid(format!(
                "weather amount is a share from 0 to 1, not {}",
                self.amount
            )));
        }
        if !(1..=MAX_GRAIN).contains(&self.grain) {
            return Err(Error::invalid(format!(
                "weather grain is 1 to {MAX_GRAIN} voxels, not {}",
                self.grain
            )));
        }
        Ok(())
    }
}

/// SplitMix64: the same on every machine, and in every version.
fn mix(value: u64) -> u64 {
    let mut value = value.wrapping_add(0x9e37_79b9_7f4a_7c15);
    value = (value ^ (value >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    value = (value ^ (value >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    value ^ (value >> 31)
}
