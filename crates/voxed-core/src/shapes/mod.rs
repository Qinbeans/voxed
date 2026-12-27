//! The shapes a model is made of. Each adds, cuts or recolours, and may be mirrored.

mod directions;
mod fill;
mod geometry;
mod mirror;
mod shape;
mod spec;

pub use directions::{Axis, Direction};
pub use geometry::{Block, Geometry};
pub use mirror::{Mirror, Reflection};
pub use shape::{Mode, Shape};
pub use spec::{Kind, ShapePatch, ShapeSpec};

/// A cell, or a whole-voxel offset.
pub type Cell = [i32; 3];
