//! Shapes, and batches of any edits.

use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::CallToolResult;
use rmcp::{tool, tool_router};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};
use voxed_core::operations::{Operation, RemoveShape, ReorderShape};
use voxed_core::shapes::{ShapePatch, ShapeSpec};
use voxed_core::{Error, Result};

use crate::mcp::server::{VoxedMcp, failure};

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Batch {
    /// 1 to 500 changes, applied in order. Each is an object with "op" (the tool's name) and
    /// that tool's own arguments, such as {"op": "edit_shape", "id": "lid", "size": [16, 16, 2]}.
    #[schemars(with = "Vec<Operation>")]
    operations: Vec<Value>,
}

impl Batch {
    /// Read one by one, so that an error can say which one it is about.
    fn read(self) -> Result<Vec<Operation>> {
        let count = self.operations.len();
        let numbered = self.operations.into_iter().enumerate();
        let read = numbered.map(|(index, value)| {
            serde_json::from_value(value).map_err(|error| {
                Error::invalid(format!(
                    "operation {} of {count}, so none were applied: {error}",
                    index + 1
                ))
            })
        });
        read.collect()
    }
}

#[tool_router(router = shape_tools, vis = "pub(in crate::mcp)")]
impl VoxedMcp {
    #[tool(
        description = "Add a shape at the end of the list, so on top of the others. mode: add, cut or recolor. Which fields apply depends on kind: box, sphere: at, size. cylinder: at, size, axis. cone: at, size, direction. wedge: at, size, direction, flat. line: from, to, thickness. voxels: cells. Returns how many voxels it changed and the model's new size."
    )]
    fn add_shape(&self, Parameters(spec): Parameters<ShapeSpec>) -> CallToolResult {
        self.operate(&[Operation::AddShape(spec)])
    }

    #[tool(
        description = "Change a shape: only the fields given change, so making a barrel longer is one new size. move_by moves it, new_id renames it, mirror {} turns mirroring off."
    )]
    fn edit_shape(&self, Parameters(patch): Parameters<ShapePatch>) -> CallToolResult {
        self.operate(&[Operation::EditShape(patch)])
    }

    #[tool(description = "Remove a shape. undo brings it back.")]
    fn remove_shape(&self, Parameters(remove): Parameters<RemoveShape>) -> CallToolResult {
        self.operate(&[Operation::RemoveShape(remove)])
    }

    #[tool(
        description = "Move a shape in the list, which decides what covers what: later shapes win. Give exactly one of position (0 is applied first), before and after."
    )]
    fn reorder_shape(&self, Parameters(reorder): Parameters<ReorderShape>) -> CallToolResult {
        self.operate(&[Operation::ReorderShape(reorder)])
    }

    #[tool(
        description = "List every shape in order, with its settings, bounds and how many voxels it changed when its turn came. 0 means it does nothing where it is.",
        annotations(read_only_hint = true)
    )]
    fn list_shapes(&self) -> CallToolResult {
        self.answer(|session| Ok(json!({ "shapes": session.shapes()? })))
    }

    #[tool(
        description = "Make many changes in one call, together or not at all, and as one undo step. Each operation is {\"op\": NAME, ...arguments}, where NAME is add_shape, edit_shape, remove_shape, reorder_shape, paint_voxels, erase_voxels, set_palette or edit_color."
    )]
    fn batch(&self, Parameters(batch): Parameters<Batch>) -> CallToolResult {
        match batch.read() {
            Ok(operations) => self.operate(&operations),
            Err(error) => failure(&error),
        }
    }
}
