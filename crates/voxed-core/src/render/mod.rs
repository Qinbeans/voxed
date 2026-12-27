//! Drawing models in software: no window and no graphics card, so the picture is the same
//! everywhere.
//!
//! The view is orthographic. Nothing shrinks with distance, so sizes can be compared and
//! counted off the picture.

mod camera;
mod capture;
mod image;
mod labels;
mod raster;
mod request;

pub use camera::{Camera, View};
pub use capture::{Angle, Panel, Picture, PictureOptions, Scene, picture, strip};
pub use image::Image;
pub use request::{PictureRequest, Shot};
