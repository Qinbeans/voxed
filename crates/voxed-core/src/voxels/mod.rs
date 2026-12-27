//! Voxels: the grid a list of shapes builds.

mod bounds;
mod build;
mod grid;
mod pick;

pub use bounds::Bounds;
pub use build::{Built, build};
pub use grid::VoxelGrid;
pub use pick::shape_at;
