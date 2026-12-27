//! What is wrong or wasteful in the model, and how large it is.

use rmcp::model::CallToolResult;
use rmcp::{tool, tool_router};
use schemars::JsonSchema;
use serde::Deserialize;

use crate::parameters::Parameters;
use crate::server::VoxedMcp;

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Check {
    /// Only this part, without what sits on it. Default: the whole model.
    part: Option<String>,
    /// The side of one voxel in metres, to tell the size in metres. Default 0.0025, as for
    /// Backup's guns; its characters use 0.03.
    voxel_metres: Option<f64>,
}

#[tool_router(router = check_tools, vis = "pub(crate)")]
impl VoxedMcp {
    #[tool(
        description = "Check the model before calling it done: its size in voxels and metres, how many voxels and triangles it has as meshed, loose voxels (pieces that no face joins to the largest piece of their part, with where they are), and palette colours that no voxel has.",
        annotations(read_only_hint = true)
    )]
    fn check(&self, Parameters(args): Parameters<Check>) -> CallToolResult {
        self.answer(|session| session.check(args.part.as_deref(), args.voxel_metres))
    }
}
