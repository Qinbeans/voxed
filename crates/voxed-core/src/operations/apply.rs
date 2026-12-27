//! Carry out one operation on a project.

use super::{Operation, colors, painting, parts, points, poses, shapes};
use crate::document::Project;
use crate::error::Result;

/// The shapes an operation was about.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Touched {
    /// Added or changed.
    pub ids: Vec<String>,
    /// Only put in another part.
    pub moved: Vec<String>,
}

impl Touched {
    fn shapes(ids: impl IntoIterator<Item = String>) -> Self {
        Self {
            ids: ids.into_iter().collect(),
            moved: Vec::new(),
        }
    }

    fn none((): ()) -> Self {
        Self::default()
    }
}

/// On an error the project may be half changed: the caller works on a copy.
pub fn apply(project: &mut Project, operation: &Operation) -> Result<Touched> {
    let one = |id: String| Touched::shapes([id]);
    match operation {
        Operation::AddShape(spec) => shapes::add(project, spec).map(one),
        Operation::EditShape(patch) => shapes::edit(project, patch).map(one),
        Operation::RemoveShape(remove) => shapes::remove(project, remove).map(Touched::none),
        Operation::ReorderShape(reorder) => shapes::reorder(project, reorder).map(one),
        Operation::MoveShapes(change) => parts::move_shapes(project, change).map(|moved| Touched {
            ids: Vec::new(),
            moved,
        }),
        Operation::SplitShape(split) => parts::split(project, split).map(Touched::shapes),
        Operation::PaintVoxels(paint) => painting::paint(project, paint).map(one),
        Operation::EraseVoxels(erase) => painting::erase(project, erase).map(one),
        Operation::SetPalette(set) => colors::set(project, set).map(Touched::none),
        Operation::EditColor(edit) => colors::edit(project, edit).map(Touched::none),
        Operation::SetPoint(point) => points::set(project, point).map(Touched::none),
        Operation::RemovePoint(remove) => points::remove(project, remove).map(Touched::none),
        Operation::AddPart(add) => parts::add(project, add).map(Touched::none),
        Operation::EditPart(edit) => parts::edit(project, edit).map(Touched::none),
        Operation::RemovePart(remove) => parts::remove(project, remove).map(Touched::none),
        Operation::SetPose(set) => poses::set(project, set).map(Touched::none),
        Operation::RemovePose(remove) => poses::remove(project, remove).map(Touched::none),
    }
}
