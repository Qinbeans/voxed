//! Where the parts are when the model stands in a pose, and whether they get in each other's
//! way there.

mod motion;
mod overlaps;
mod placement;
mod turning;

pub use motion::{Frame, Motion, Watched, motion};
pub use overlaps::{Overlap, Overlaps, Placed, overlaps};
pub use placement::{Placement, placements, turned, turned_track};
pub use turning::sin_cos;
