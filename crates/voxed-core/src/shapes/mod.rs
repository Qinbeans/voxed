//! The shapes a model is made of. Each adds, cuts or recolours, and may be mirrored.

mod directions;
mod fill;
mod geometry;
mod mirror;
mod placing;
mod repeat;
mod section;
mod shape;
mod spec;
mod split;
mod weather;

pub use directions::{Axis, Direction};
pub use geometry::{Block, Geometry};
pub use mirror::{Mirror, Reflection};
pub use placing::{Anchor, Placing, turn};
pub use repeat::Repeat;
pub use section::{Section, Thickness};
pub use shape::{Mode, Shape};
pub use spec::{Grow, Kind, ShapePatch, ShapeSpec};
pub use weather::Weather;

/// A cell, or a whole-voxel offset.
pub type Cell = [i32; 3];
