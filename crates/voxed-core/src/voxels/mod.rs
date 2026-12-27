//! Voxels: the grid a list of shapes builds.

mod bounds;
mod build;
mod grid;

pub use bounds::Bounds;
pub use build::{Built, build};
pub use grid::VoxelGrid;
