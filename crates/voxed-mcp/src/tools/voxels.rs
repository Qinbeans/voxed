//! Single voxels.

use rmcp::model::CallToolResult;
use rmcp::{tool, tool_router};
use voxed_core::operations::{EraseVoxels, Operation, PaintVoxels};

use crate::parameters::Parameters;
use crate::server::VoxedMcp;

#[tool_router(router = voxel_tools, vis = "pub(crate)")]
impl VoxedMcp {
    #[tool(
        description = "Paint single voxels on top of the shapes, for details no shape fits. They are kept as a shape of kind voxels, whose id is returned; painting again with the same color adds to it."
    )]
    fn paint_voxels(&self, Parameters(paint): Parameters<PaintVoxels>) -> CallToolResult {
        self.operate("paint_voxels", &[Operation::PaintVoxels(paint)])
    }

    #[tool(
        description = "Empty single voxels, whatever put them there. Kept as a voxels shape that cuts."
    )]
    fn erase_voxels(&self, Parameters(erase): Parameters<EraseVoxels>) -> CallToolResult {
        self.operate("erase_voxels", &[Operation::EraseVoxels(erase)])
    }
}
