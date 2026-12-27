//! A named piece of a model.
//!
//! Every project has exactly one for now, called `main`. Jointed models will have several:
//! `parent`, `joint` and `attach` then become optional fields here, and `clips` one on
//! [`Project`](super::Project). Projects saved without them mean the same as they do today,
//! so no saved file has to be converted.

use serde::{Deserialize, Serialize};

use crate::shapes::Shape;

pub const MAIN: &str = "main";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Part {
    pub name: String,
    /// Applied first to last: later shapes win.
    pub shapes: Vec<Shape>,
}

impl Default for Part {
    fn default() -> Self {
        Self {
            name: MAIN.to_owned(),
            shapes: Vec::new(),
        }
    }
}
