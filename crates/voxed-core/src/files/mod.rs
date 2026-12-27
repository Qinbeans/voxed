//! Reading and writing: only inside one folder, and projects as readable JSON.

mod json;
mod project_file;
mod workspace;

pub use json::to_text as json_text;
pub use project_file::{PROJECT_EXTENSION, from_text, to_text};
pub use workspace::Workspace;
