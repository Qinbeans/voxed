//! What the frontend can ask for. `async` keeps the work off the thread that draws the window.

pub mod agents;
pub mod editing;
pub mod files;
pub mod looking;

use crate::state::CommandError;

type Answer<T> = Result<T, CommandError>;
