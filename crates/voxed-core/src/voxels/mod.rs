//! Voxels: the grid each part's shapes build.

mod bounds;
mod build;
mod grid;
mod loose;
mod pick;

pub use bounds::Bounds;
pub use build::{Built, BuiltPart, build};
pub use grid::VoxelGrid;
pub use loose::{Piece, pieces};
pub use pick::shape_at;
