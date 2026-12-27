//! VoxEd's Model Context Protocol server, and the project it shares with a window.
//!
//! The same tools are served in two ways: by `voxed mcp` over stdio, where agents have the
//! project to themselves, and by the open window over HTTP on this machine only, where a
//! person sees every change and may edit too. [`shared::Shared`] is what they meet in.

#[cfg(feature = "http")]
pub mod http;
mod parameters;
mod server;
pub mod shared;
#[cfg(feature = "stdio")]
pub mod stdio;
mod tools;
