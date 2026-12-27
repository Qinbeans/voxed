//! Shapes, and batches of any edits.

use rmcp::model::CallToolResult;
use rmcp::{tool, tool_router};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};
use voxed_core::operations::{Operation, RemoveShape, ReorderShape};
use voxed_core::shapes::{ShapePatch, ShapeSpec};

use crate::parameters::Parameters;
use crate::server::{VoxedMcp, failure};

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Batch {
    /// 1 to 500 changes, applied in order. Each is an object with "op" (the tool's name) and
    /// that tool's own arguments, such as {"op": "edit_shape", "id": "lid", "size": [16, 16, 2]}.
    #[schemars(with = "Vec<Operation>")]
    operations: Vec<Value>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ListShapes {
    /// Only the shapes in this part. Default: all.
    part: Option<String>,
}

#[tool_router(router = shape_tools, vis = "pub(crate)")]
impl VoxedMcp {
    #[tool(
        description = "Add a shape at the end of its part's list, so on top of the others there. mode: add, cut or recolor. Which fields apply depends on kind: box, sphere: at, size. cylinder: at, size, axis. cone: at, size, direction. wedge: at, size, direction, flat. line: from, to, section, thickness (section box makes a slanted bar with flat sides). voxels: cells. Any shape may have mirror and repeat, and weather to mix a few colours over it, the same every time for the same seed. Returns how many voxels it changed and the model's new size."
    )]
    fn add_shape(&self, Parameters(spec): Parameters<ShapeSpec>) -> CallToolResult {
        self.operate("add_shape", [Operation::AddShape(spec)])
    }

    #[tool(
        description = "Change a shape: only the fields given change, so making a barrel longer is one new size. move_by moves it, new_id renames it, mirror {} turns mirroring off."
    )]
    fn edit_shape(&self, Parameters(patch): Parameters<ShapePatch>) -> CallToolResult {
        self.operate("edit_shape", [Operation::EditShape(patch)])
    }

    #[tool(description = "Remove a shape. undo brings it back.")]
    fn remove_shape(&self, Parameters(remove): Parameters<RemoveShape>) -> CallToolResult {
        self.operate("remove_shape", [Operation::RemoveShape(remove)])
    }

    #[tool(
        description = "Move a shape in its part's list, which decides what covers what: later shapes win. Give exactly one of position (0 is applied first), before and after."
    )]
    fn reorder_shape(&self, Parameters(reorder): Parameters<ReorderShape>) -> CallToolResult {
        self.operate("reorder_shape", [Operation::ReorderShape(reorder)])
    }

    #[tool(
        description = "List the shapes in order, part by part, with its settings, bounds and how many voxels it changed when its turn came. 0 means it does nothing where it is.",
        annotations(read_only_hint = true)
    )]
    fn list_shapes(&self, Parameters(args): Parameters<ListShapes>) -> CallToolResult {
        let part = args.part.as_deref();
        self.answer(|session| Ok(json!({ "shapes": session.shapes(part)? })))
    }

    #[tool(
        description = "Make many changes in one call, together or not at all, and as one undo step. Each operation is {\"op\": NAME, ...arguments}, where NAME is add_shape, edit_shape, remove_shape, reorder_shape, move_shapes, split_shape, paint_voxels, erase_voxels, set_palette, edit_color, set_point, remove_point, add_part, edit_part, remove_part, set_pose or remove_pose."
    )]
    fn batch(&self, Parameters(batch): Parameters<Batch>) -> CallToolResult {
        match Operation::read_all(batch.operations) {
            Ok(operations) => self.operate_all("batch", operations),
            Err(error) => failure(&error),
        }
    }
}
