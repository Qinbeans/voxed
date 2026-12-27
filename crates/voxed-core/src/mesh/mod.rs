//! Turning voxels into the rectangles that are drawn.

mod faces;
mod mesher;

pub use faces::{FACES, Face};
pub use mesher::{Mesh, Quad, mesh};
