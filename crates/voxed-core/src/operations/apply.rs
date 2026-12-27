//! Carry out one operation on a project.

use super::exchanging::{self, Arrival};
use super::{Operation, clips, colors, painting, parts, points, poses, shapes};
use crate::document::Project;
use crate::error::Result;

/// The shapes an operation was about.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Touched {
    /// Added or changed.
    pub ids: Vec<String>,
    /// Only put in another part.
    pub moved: Vec<String>,
    /// Parts that came from other files.
    pub arrivals: Vec<Arrival>,
    /// Shapes that cannot be turned exactly, and are painted voxels now.
    pub became_voxels: Vec<String>,
}

impl Touched {
    fn shapes(ids: impl IntoIterator<Item = String>) -> Self {
        Self {
            ids: ids.into_iter().collect(),
            ..Self::default()
        }
    }

    fn turned(became_voxels: Vec<String>) -> Self {
        Self {
            became_voxels,
            ..Self::default()
        }
    }

    fn arrived(arrival: Option<Arrival>) -> Self {
        Self {
            arrivals: arrival.into_iter().collect(),
            ..Self::default()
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
            moved,
            ..Touched::default()
        }),
        Operation::SplitShape(split) => parts::split(project, split).map(Touched::shapes),
        Operation::PaintVoxels(paint) => painting::paint(project, paint).map(one),
        Operation::EraseVoxels(erase) => painting::erase(project, erase).map(one),
        Operation::SetPalette(set) => colors::set(project, set).map(Touched::none),
        Operation::EditColor(edit) => colors::edit(project, edit).map(Touched::none),
        Operation::SetPoint(point) => points::set(project, point).map(Touched::turned),
        Operation::RemovePoint(remove) => points::remove(project, remove).map(Touched::none),
        Operation::AddPart(add) => parts::add(project, add).map(Touched::arrived),
        Operation::EditPart(edit) => parts::edit(project, edit).map(Touched::turned),
        Operation::ExchangePart(change) => {
            let source = change.loaded.get(&change.file)?;
            let from_part = change.from_part.as_deref();
            let arrival = exchanging::exchange(project, &change.part, source, from_part)?;
            Ok(Touched::arrived(Some(arrival)))
        }
        Operation::RemovePart(remove) => parts::remove(project, remove).map(Touched::none),
        Operation::SetPose(set) => poses::set(project, set).map(Touched::none),
        Operation::SetClip(set) => clips::set(project, set).map(Touched::none),
        Operation::RemoveClip(remove) => clips::remove(project, remove).map(Touched::none),
        Operation::RemovePose(remove) => poses::remove(project, remove).map(Touched::none),
    }
}
