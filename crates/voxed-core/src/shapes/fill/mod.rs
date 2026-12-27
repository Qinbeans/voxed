//! Turning shapes into cells. A cell belongs to a round shape when its middle is inside.

mod beam;
mod line;
mod solids;

pub use beam::{beam, beam_sides};
pub use line::{brush_start, line, line_steps};
pub use solids::{block, cone, cylinder, sphere, wedge};
