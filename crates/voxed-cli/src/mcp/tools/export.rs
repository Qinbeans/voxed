//! Files for the game.

use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::CallToolResult;
use rmcp::{tool, tool_router};
use schemars::JsonSchema;
use serde::Deserialize;

use crate::mcp::server::VoxedMcp;

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Export {
    /// The file to write, ending in .vox. An existing one is replaced.
    file: String,
}

#[tool_router(router = export_tools, vis = "pub(in crate::mcp)")]
impl VoxedMcp {
    #[tool(
        description = "Write the model as a MagicaVoxel .vox file for the game, cropped to its voxels. Returns its size, and the offset: a project coordinate minus the offset is the coordinate in the file."
    )]
    fn export(&self, Parameters(args): Parameters<Export>) -> CallToolResult {
        self.answer(|session| session.export_vox(&args.file))
    }
}
