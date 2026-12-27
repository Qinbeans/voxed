//! Everything that can be done to a project. The window and the MCP server both use these,
//! and nothing changes a project any other way.

mod apply;
mod colors;
mod painting;
mod points;
mod shapes;

use schemars::JsonSchema;
use serde::Serialize;
use serde_json::Value;

pub use apply::apply;
pub use colors::{EditColor, SetPalette};
pub use painting::{EraseVoxels, PaintMode, PaintVoxels};
pub use points::RemovePoint;
pub use shapes::{RemoveShape, ReorderShape};

use crate::document::Point;
use crate::error::{Error, Result, list};
use crate::input;
use crate::shapes::{ShapePatch, ShapeSpec};

const NAMES: [&str; 10] = [
    "add_shape",
    "edit_shape",
    "remove_shape",
    "reorder_shape",
    "paint_voxels",
    "erase_voxels",
    "set_palette",
    "edit_color",
    "set_point",
    "remove_point",
];

/// One change. In a batch, `op` names it and the other fields are those of the tool with the
/// same name.
#[derive(Clone, Debug, PartialEq, Serialize, JsonSchema)]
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
    SetPoint(Point),
    RemovePoint(RemovePoint),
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
            Self::SetPoint(_) => "set_point",
            Self::RemovePoint(_) => "remove_point",
        }
    }

    /// Read `{"op": NAME, ...}`. Serde could do it in one go, but its errors would not say
    /// which field was wrong.
    pub fn read(mut value: Value) -> Result<Self> {
        let op = value.as_object_mut().and_then(|fields| fields.remove("op"));
        let op = op.as_ref().and_then(Value::as_str).unwrap_or_default();
        Ok(match op {
            "add_shape" => Self::AddShape(input::read(value)?),
            "edit_shape" => Self::EditShape(input::read(value)?),
            "remove_shape" => Self::RemoveShape(input::read(value)?),
            "reorder_shape" => Self::ReorderShape(input::read(value)?),
            "paint_voxels" => Self::PaintVoxels(input::read(value)?),
            "erase_voxels" => Self::EraseVoxels(input::read(value)?),
            "set_palette" => Self::SetPalette(input::read(value)?),
            "edit_color" => Self::EditColor(input::read(value)?),
            "set_point" => Self::SetPoint(input::read(value)?),
            "remove_point" => Self::RemovePoint(input::read(value)?),
            _ => {
                return Err(Error::invalid(format!(
                    "`op` must be one of {}, not {op:?}",
                    list(NAMES)
                )));
            }
        })
    }

    /// Read a batch. An error says which operation it is about.
    pub fn read_all(values: Vec<Value>) -> Result<Vec<Self>> {
        let count = values.len();
        let numbered = values.into_iter().enumerate();
        let read = numbered.map(|(index, value)| {
            Self::read(value).map_err(|error| {
                error.within(format!(
                    "operation {} of {count}, so none were applied",
                    index + 1
                ))
            })
        });
        read.collect()
    }
}
