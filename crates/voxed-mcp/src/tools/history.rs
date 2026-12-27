//! Going back, and forward again.

use rmcp::model::CallToolResult;
use rmcp::{tool, tool_router};
use schemars::JsonSchema;
use serde::Deserialize;
use voxed_core::editor::Author;

use crate::parameters::Parameters;
use crate::server::VoxedMcp;

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Steps {
    /// How many changes, default 1. A batch counts as one.
    #[serde(default = "one")]
    steps: usize,
}

fn one() -> usize {
    1
}

#[tool_router(router = history_tools, vis = "pub(crate)")]
impl VoxedMcp {
    #[tool(
        description = "Undo the last change, or several. Up to 100 are kept, also across saving. Returns what was undone. While a person has the project open in the window, it stops at their changes."
    )]
    fn undo(&self, Parameters(args): Parameters<Steps>) -> CallToolResult {
        self.change("undo", |session| session.undo(Author::Agent, args.steps))
    }

    #[tool(description = "Bring back what undo took away, until something else is changed.")]
    fn redo(&self, Parameters(args): Parameters<Steps>) -> CallToolResult {
        self.change("redo", |session| session.redo(Author::Agent, args.steps))
    }
}
