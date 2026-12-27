//! The palette.

use rmcp::model::CallToolResult;
use rmcp::{tool, tool_router};
use voxed_core::operations::{EditColor, Operation, SetPalette};

use crate::parameters::Parameters;
use crate::server::VoxedMcp;

#[tool_router(router = color_tools, vis = "pub(crate)")]
impl VoxedMcp {
    #[tool(
        description = "Add colors to the palette, or change those whose name is already there. With replace: true the given colors become the whole palette; colors in use must be among them. At most 255."
    )]
    fn set_palette(&self, Parameters(set): Parameters<SetPalette>) -> CallToolResult {
        self.operate("set_palette", &[Operation::SetPalette(set)])
    }

    #[tool(
        description = "Change one palette color or rename it. Every shape that uses it follows."
    )]
    fn edit_color(&self, Parameters(edit): Parameters<EditColor>) -> CallToolResult {
        self.operate("edit_color", &[Operation::EditColor(edit)])
    }
}
