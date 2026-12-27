//! Going back, and forward again.

use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::CallToolResult;
use rmcp::{tool, tool_router};
use schemars::JsonSchema;
use serde::Deserialize;

use crate::mcp::server::VoxedMcp;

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

#[tool_router(router = history_tools, vis = "pub(in crate::mcp)")]
impl VoxedMcp {
    #[tool(
        description = "Undo the last change, or several. Up to 100 are kept, also across saving. Returns what was undone."
    )]
    fn undo(&self, Parameters(args): Parameters<Steps>) -> CallToolResult {
        self.answer(|session| session.undo(args.steps))
    }

    #[tool(description = "Bring back what undo took away, until something else is changed.")]
    fn redo(&self, Parameters(args): Parameters<Steps>) -> CallToolResult {
        self.answer(|session| session.redo(args.steps))
    }
}
