//! Where the parts are when the model stands in a pose, and whether they get in each other's
//! way there.

mod overlaps;
mod placement;
mod turning;

pub use overlaps::{Overlap, Overlaps, Placed, overlaps};
pub use placement::{Placement, placements, turned};
pub use turning::sin_cos;
