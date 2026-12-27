//! Parts, what sits on what, and poses.

use rmcp::model::CallToolResult;
use rmcp::{tool, tool_router};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::Value;
use voxed_core::operations::{
    AddPart, EditPart, MoveShapes, Operation, RemovePart, RemovePose, SetPose, SplitShape,
};

use crate::parameters::{Parameters, PoseArgument};
use crate::server::VoxedMcp;

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ListParts {
    /// Look at the parts in this pose: its name, or one written out, such as
    /// {"stock": {"turn": [0, 0, 180]}}. Default: as modelled.
    #[serde(default)]
    #[schemars(with = "Option<PoseArgument>")]
    pose: Option<Value>,
}

#[tool_router(router = part_tools, vis = "pub(crate)")]
impl VoxedMcp {
    #[tool(
        description = "Add an empty part, such as a stock, that sits on a point of another part. All parts use the same coordinates, so model it where it belongs. Fill it with add_shape and its part, or with move_shapes. A cut or recolor changes only its own part. Each part may be 255 voxels on each side."
    )]
    fn add_part(&self, Parameters(add): Parameters<AddPart>) -> CallToolResult {
        self.operate("add_part", &[Operation::AddPart(add)])
    }

    #[tool(
        description = "Rename a part, put it on another point (it moves there with all that sits on it), or say what it turns about."
    )]
    fn edit_part(&self, Parameters(edit): Parameters<EditPart>) -> CallToolResult {
        self.operate("edit_part", &[Operation::EditPart(edit)])
    }

    #[tool(
        description = "Remove a part with its shapes. To keep them, use move_shapes first. undo brings it back."
    )]
    fn remove_part(&self, Parameters(remove): Parameters<RemovePart>) -> CallToolResult {
        self.operate("remove_part", &[Operation::RemovePart(remove)])
    }

    #[tool(
        description = "List the parts, each after the one it sits on: size, bounds, voxels, joint, and points with what sits on them. Also the poses, and overlaps: parts with voxels in the same cells, how many and where. With a pose, everything is as it is in that pose, which shows whether a folded stock clears the rest and how long the model is then.",
        annotations(read_only_hint = true)
    )]
    fn list_parts(&self, Parameters(args): Parameters<ListParts>) -> CallToolResult {
        self.answer(|session| session.parts(args.pose.as_ref()))
    }

    #[tool(
        description = "Put shapes in another part, where they stay in the same places and the same order. Name many at once with *, such as [\"stock*\", \"butt*\"]. A cut or recolor works only in the part it is in, so move it with what it changes; those that do nothing any more are returned with a warning."
    )]
    fn move_shapes(&self, Parameters(change): Parameters<MoveShapes>) -> CallToolResult {
        self.operate("move_shapes", &[Operation::MoveShapes(change)])
    }

    #[tool(
        description = "Cut a shape in two pieces without changing the model, to put them in different parts: a box anywhere, a cylinder across its length, a wedge across its width, painted voxels, and a row between two of its copies."
    )]
    fn split_shape(&self, Parameters(split): Parameters<SplitShape>) -> CallToolResult {
        self.operate("split_shape", &[Operation::SplitShape(split)])
    }

    #[tool(
        description = "Name a way for the parts to stand, such as a stock folded: per part, a turn around its joint and a move. The model itself does not change. Look at it with capture and its pose, and check it with list_parts. export writes the poses."
    )]
    fn set_pose(&self, Parameters(set): Parameters<SetPose>) -> CallToolResult {
        self.operate("set_pose", &[Operation::SetPose(set)])
    }

    #[tool(description = "Remove a pose.")]
    fn remove_pose(&self, Parameters(remove): Parameters<RemovePose>) -> CallToolResult {
        self.operate("remove_pose", &[Operation::RemovePose(remove)])
    }
}
