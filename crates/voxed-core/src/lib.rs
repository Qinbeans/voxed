//! VoxEd's core: everything the window and the MCP server share, with no Tauri in it.
//!
//! A [`document::Project`] is a tree of parts, each a list of shapes that are combined in order
//! into voxels ([`voxels::build`]). Every change goes through [`editor::Editor`] as
//! [`operations::Operation`]s, so it can be undone whoever made it.
//!
//! Coordinates are MagicaVoxel's: **X right, Y away from the viewer, Z up**, in whole
//! voxels. Cell `n` fills the space from `n` to `n + 1`.

pub mod config;
pub mod document;
pub mod editor;
pub mod error;
pub mod export;
pub mod files;
pub mod input;
pub mod mesh;
pub mod operations;
pub mod posing;
pub mod render;
pub mod session;
pub mod shapes;
pub mod voxels;

pub use error::{Error, Result};
