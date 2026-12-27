//! Named places on the model.

use rmcp::model::CallToolResult;
use rmcp::{tool, tool_router};
use voxed_core::document::Point;
use voxed_core::operations::{Operation, RemovePoint};

use crate::parameters::Parameters;
use crate::server::VoxedMcp;

#[tool_router(router = point_tools, vis = "pub(crate)")]
impl VoxedMcp {
    #[tool(
        description = "Name a place on the model for the game to find, such as origin, grip, muzzle or sight, or move the point with that name. Whole numbers lie between cells, halves in the middle of one. describe_project lists them, capture draws them with points: true, and export writes them."
    )]
    fn set_point(&self, Parameters(point): Parameters<Point>) -> CallToolResult {
        self.operate("set_point", &[Operation::SetPoint(point)])
    }

    #[tool(description = "Remove a named point.")]
    fn remove_point(&self, Parameters(remove): Parameters<RemovePoint>) -> CallToolResult {
        self.operate("remove_point", &[Operation::RemovePoint(remove)])
    }
}
