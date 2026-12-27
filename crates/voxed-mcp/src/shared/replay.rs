//! A batch taken apart again, so that a person can watch it being built.
//!
//! The batch itself was applied in one go, and the agent does not wait for this.

use voxed_core::document::{Difference, Project};
use voxed_core::operations::{Operation, apply};

/// Most steps shown, however long the batch: more would take too long to watch.
const MAX_STEPS: usize = 24;

pub struct Replay {
    before: Project,
    /// The project after each step.
    projects: Vec<Project>,
}

impl Replay {
    /// `None` for a single operation, which needs no taking apart.
    pub fn of(before: Project, operations: &[Operation]) -> Option<Self> {
        if operations.len() < 2 {
            return None;
        }
        let at_once = operations.len().div_ceil(MAX_STEPS);
        let mut project = before.clone();
        let mut projects = Vec::new();
        for some in operations.chunks(at_once) {
            for operation in some {
                apply(&mut project, operation).ok()?;
            }
            projects.push(project.clone());
        }
        Some(Self { before, projects })
    }

    /// The shapes each step adds or changes.
    pub fn steps(&self) -> Vec<Vec<String>> {
        let starts = [&self.before].into_iter().chain(&self.projects);
        let steps = starts.zip(&self.projects).map(|(start, end)| {
            let difference = Difference::between(start, end);
            let renamed = difference.renamed.into_iter().map(|(_, new)| new);
            let shapes = difference.added.into_iter().chain(difference.changed);
            shapes.chain(renamed).collect()
        });
        steps.collect()
    }

    pub fn project(&self, step: usize) -> Option<Project> {
        self.projects.get(step).cloned()
    }
}
