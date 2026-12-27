//! What a project is, and nothing about how it is changed, drawn or stored.

mod check;
mod color;
mod difference;
mod names;
mod palette;
mod part;
mod point;
mod pose;
mod project;

pub use color::Rgb;
pub use difference::Difference;
pub use names::check_name;
pub use palette::{Palette, PaletteColor};
pub use part::{Mount, Part, Seat};
pub use point::{Point, Position};
pub use pose::{Pose, Stand};
pub use project::Project;
