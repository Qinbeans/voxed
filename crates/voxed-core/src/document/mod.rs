//! What a project is, and nothing about how it is changed, drawn or stored.

mod color;
mod names;
mod palette;
mod part;
mod project;

pub use color::Rgb;
pub use names::check_name;
pub use palette::{Palette, PaletteColor};
pub use part::Part;
pub use project::Project;
