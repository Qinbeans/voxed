//! Carry out one operation on a project.

use super::{Operation, colors, painting, points, shapes};
use crate::document::Project;
use crate::error::Result;

/// Returns the id of the shape it was about, if any. On an error the project may be half
/// changed: the caller works on a copy.
pub fn apply(project: &mut Project, operation: &Operation) -> Result<Option<String>> {
    match operation {
        Operation::AddShape(spec) => shapes::add(project, spec).map(Some),
        Operation::EditShape(patch) => shapes::edit(project, patch).map(Some),
        Operation::RemoveShape(remove) => shapes::remove(project, remove).map(|()| None),
        Operation::ReorderShape(reorder) => shapes::reorder(project, reorder).map(Some),
        Operation::PaintVoxels(paint) => painting::paint(project, paint).map(Some),
        Operation::EraseVoxels(erase) => painting::erase(project, erase).map(Some),
        Operation::SetPalette(set) => colors::set(project, set).map(|()| None),
        Operation::EditColor(edit) => colors::edit(project, edit).map(|()| None),
        Operation::SetPoint(point) => points::set(project, point).map(|()| None),
        Operation::RemovePoint(remove) => points::remove(project, remove).map(|()| None),
    }
}
