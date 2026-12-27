//! The palette.

use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::CallToolResult;
use rmcp::{tool, tool_router};
use voxed_core::operations::{EditColor, Operation, SetPalette};

use crate::mcp::server::VoxedMcp;

#[tool_router(router = color_tools, vis = "pub(in crate::mcp)")]
impl VoxedMcp {
    #[tool(
        description = "Add colors to the palette, or change those whose name is already there. With replace: true the given colors become the whole palette; colors in use must be among them. At most 255."
    )]
    fn set_palette(&self, Parameters(set): Parameters<SetPalette>) -> CallToolResult {
        self.operate(&[Operation::SetPalette(set)])
    }

    #[tool(
        description = "Change one palette color or rename it. Every shape that uses it follows."
    )]
    fn edit_color(&self, Parameters(edit): Parameters<EditColor>) -> CallToolResult {
        self.operate(&[Operation::EditColor(edit)])
    }
}
