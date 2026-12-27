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
    /// New place in its part's list: 0 is applied first, and later shapes win.
    pub position: Option<usize>,
    /// Put it just before the shape with this id.
    pub before: Option<String>,
    /// Put it just after the shape with this id.
    pub after: Option<String>,
}

pub fn add(project: &mut Project, spec: &ShapeSpec) -> Result<String> {
    let mut spec = spec.clone();
    let part = project.part_or_root(spec.part.take().as_deref())?;
    let given = spec.id.is_some();
    let kind = spec.kind.name();
    let mut shape = Shape::try_from(spec)?;
    if !given {
        shape.id = free_id(project, kind);
    }
    refuse_taken(project, &shape.id)?;
    let id = shape.id.clone();
    project.parts[part].shapes.push(shape);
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

pub fn refuse_taken(project: &Project, id: &str) -> Result<()> {
    if project.shapes().any(|shape| shape.id == id) {
        return Err(Error::conflict(format!(
            "there is already a shape called {id:?}: use another id, or edit_shape to change it"
        )));
    }
    Ok(())
}

pub fn edit(project: &mut Project, patch: &ShapePatch) -> Result<String> {
    let (part, place) = project.locate(&patch.id)?;
    if patch.is_empty() {
        return Err(Error::invalid(format!(
            "nothing to change on shape {:?}: give at least one field besides id",
            patch.id
        )));
    }
    if let Some(new_id) = patch.new_id.as_ref().filter(|new_id| **new_id != patch.id) {
        refuse_taken(project, new_id)?;
    }
    let shape = &mut project.parts[part].shapes[place];
    *shape = patch.apply(shape)?;
    Ok(shape.id.clone())
}

pub fn remove(project: &mut Project, remove: &RemoveShape) -> Result<()> {
    let (part, place) = project.locate(&remove.id)?;
    project.parts[part].shapes.remove(place);
    Ok(())
}

pub fn reorder(project: &mut Project, reorder: &ReorderShape) -> Result<String> {
    let ReorderShape {
        id,
        position,
        before,
        after,
    } = reorder;
    let (part, from) = project.locate(id)?;
    let last = project.parts[part].shapes.len() - 1;
    // Positions of neighbours are worked out as if the shape were already taken out.
    let without = |neighbour: &str| -> Result<usize> {
        if neighbour == id {
            return Err(Error::invalid(format!(
                "shape {id:?} cannot be placed next to itself"
            )));
        }
        let (other, at) = project.locate(neighbour)?;
        if other != part {
            let [here, there] = [part, other].map(|part| &project.parts[part].name);
            return Err(Error::invalid(format!(
                "shape {id:?} is in part {here:?} and {neighbour:?} in part {there:?}, and the \
                 order counts only within one: use move_shapes to change its part"
            )));
        }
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
    let shapes = &mut project.parts[part].shapes;
    let shape = shapes.remove(from);
    shapes.insert(to, shape);
    Ok(id.clone())
}
