//! Everything that can be done to a project. The window and the MCP server both use these,
//! and nothing changes a project any other way.

mod apply;
mod colors;
mod painting;
mod shapes;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

pub use apply::apply;
pub use colors::{EditColor, SetPalette};
pub use painting::{EraseVoxels, PaintMode, PaintVoxels};
pub use shapes::{RemoveShape, ReorderShape};

use crate::shapes::{ShapePatch, ShapeSpec};

/// One change. In a batch, `op` names it and the other fields are those of the tool with the
/// same name.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum Operation {
    AddShape(ShapeSpec),
    EditShape(ShapePatch),
    RemoveShape(RemoveShape),
    ReorderShape(ReorderShape),
    PaintVoxels(PaintVoxels),
    EraseVoxels(EraseVoxels),
    SetPalette(SetPalette),
    EditColor(EditColor),
}

impl Operation {
    pub fn name(&self) -> &'static str {
        match self {
            Self::AddShape(_) => "add_shape",
            Self::EditShape(_) => "edit_shape",
            Self::RemoveShape(_) => "remove_shape",
            Self::ReorderShape(_) => "reorder_shape",
            Self::PaintVoxels(_) => "paint_voxels",
            Self::EraseVoxels(_) => "erase_voxels",
            Self::SetPalette(_) => "set_palette",
            Self::EditColor(_) => "edit_color",
        }
    }
}
