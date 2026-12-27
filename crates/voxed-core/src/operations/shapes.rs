//! Adding, changing, removing and ordering shapes.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::document::Project;
use crate::error::{Error, Result};
use crate::shapes::{Shape, ShapePatch, ShapeSpec};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RemoveShape {
    /// The shape to remove.
    pub id: String,
}

/// Give exactly one of position, before and after.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ReorderShape {
    /// The shape to move.
    pub id: String,
    /// New place in the list: 0 is applied first, and later shapes win.
    pub position: Option<usize>,
    /// Put it just before the shape with this id.
    pub before: Option<String>,
    /// Put it just after the shape with this id.
    pub after: Option<String>,
}

pub fn add(project: &mut Project, spec: &ShapeSpec) -> Result<String> {
    let mut shape = Shape::try_from(spec.clone())?;
    if spec.id.is_none() {
        shape.id = free_id(project, spec.kind.name());
    }
    refuse_taken(project, &shape.id)?;
    let id = shape.id.clone();
    project.shapes_mut().push(shape);
    Ok(id)
}

/// `box-1`, `box-2` and so on: the first that is free.
pub fn free_id(project: &Project, kind: &str) -> String {
    let taken = |id: &str| project.shapes().any(|shape| shape.id == id);
    let mut number = 1;
    loop {
        let id = format!("{kind}-{number}");
        if !taken(&id) {
            return id;
        }
        number += 1;
    }
}

fn refuse_taken(project: &Project, id: &str) -> Result<()> {
    if project.shapes().any(|shape| shape.id == id) {
        return Err(Error::conflict(format!(
            "there is already a shape called {id:?}: use another id, or edit_shape to change it"
        )));
    }
    Ok(())
}

pub fn edit(project: &mut Project, patch: &ShapePatch) -> Result<String> {
    let position = project.shape_position(&patch.id)?;
    if patch.is_empty() {
        return Err(Error::invalid(format!(
            "nothing to change on shape {:?}: give at least one field besides id",
            patch.id
        )));
    }
    if let Some(new_id) = patch.new_id.as_ref().filter(|new_id| **new_id != patch.id) {
        refuse_taken(project, new_id)?;
    }
    let shapes = project.shapes_mut();
    shapes[position] = patch.apply(&shapes[position])?;
    Ok(shapes[position].id.clone())
}

pub fn remove(project: &mut Project, remove: &RemoveShape) -> Result<()> {
    let position = project.shape_position(&remove.id)?;
    project.shapes_mut().remove(position);
    Ok(())
}

pub fn reorder(project: &mut Project, reorder: &ReorderShape) -> Result<String> {
    let ReorderShape {
        id,
        position,
        before,
        after,
    } = reorder;
    let from = project.shape_position(id)?;
    let last = project.shapes().count() - 1;
    // Positions of neighbours are worked out as if the shape were already taken out.
    let without = |neighbour: &str| -> Result<usize> {
        if neighbour == id {
            return Err(Error::invalid(format!(
                "shape {id:?} cannot be placed next to itself"
            )));
        }
        let at = project.shape_position(neighbour)?;
        Ok(if at > from { at - 1 } else { at })
    };
    let to = match (position, before, after) {
        (Some(position), None, None) if *position <= last => *position,
        (Some(position), None, None) => {
            return Err(Error::invalid(format!(
                "position {position} is past the end: use 0 (applied first) to {last}"
            )));
        }
        (None, Some(before), None) => without(before)?,
        (None, None, Some(after)) => without(after)? + 1,
        _ => {
            return Err(Error::invalid(
                "give exactly one of position, before and after",
            ));
        }
    };
    let shapes = project.shapes_mut();
    let shape = shapes.remove(from);
    shapes.insert(to, shape);
    Ok(id.clone())
}
