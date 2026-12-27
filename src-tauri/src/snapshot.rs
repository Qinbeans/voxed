//! Everything the panels show, sent after each change. What is being dragged is included.

use serde::Serialize;
use voxed_core::Result;
use voxed_core::session::{ProjectSummary, Session, ShapeSummary};
use voxed_core::voxels::Bounds;

#[derive(Serialize)]
pub struct Snapshot {
    pub project: ProjectSummary,
    pub shapes: Vec<ShapeView>,
}

#[derive(Serialize)]
pub struct ShapeView {
    #[serde(flatten)]
    pub summary: ShapeSummary,
    /// The shape itself, without repeats and mirrored copies: what the handles are on.
    pub first: Bounds,
}

impl Snapshot {
    pub fn of(session: &Session) -> Result<Self> {
        let shapes = session.editor()?.shown().project.shapes();
        let (project, summaries) = session.describe_shown()?;
        Ok(Self {
            project,
            shapes: summaries
                .into_iter()
                .zip(shapes)
                .map(|(summary, shape)| ShapeView {
                    summary,
                    first: shape.geometry.bounds(),
                })
                .collect(),
        })
    }
}
