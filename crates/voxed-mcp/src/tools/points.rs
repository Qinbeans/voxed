//! Named places on the model.

use rmcp::model::CallToolResult;
use rmcp::{tool, tool_router};
use voxed_core::operations::{Operation, RemovePoint, SetPoint};

use crate::parameters::Parameters;
use crate::server::VoxedMcp;

#[tool_router(router = point_tools, vis = "pub(crate)")]
impl VoxedMcp {
    #[tool(
        description = "Name a place on the model for the game to find, such as origin, grip, muzzle or sight, or move the point with that name. Parts sit on points, and move and turn with them: turn lets one light fit a rail on top, on either side or below. Whole numbers lie between cells, halves in the middle of one. describe_project lists them, capture draws them with points: true, and export writes them."
    )]
    fn set_point(&self, Parameters(point): Parameters<SetPoint>) -> CallToolResult {
        self.operate("set_point", [Operation::SetPoint(point)])
    }

    #[tool(description = "Remove a named point that no part sits on.")]
    fn remove_point(&self, Parameters(remove): Parameters<RemovePoint>) -> CallToolResult {
        self.operate("remove_point", [Operation::RemovePoint(remove)])
    }
}
