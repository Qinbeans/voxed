//! Undo and redo, as whole copies of the project: it is a list of shapes, so they are small.

use std::collections::VecDeque;

use crate::config::limits::MAX_HISTORY;
use crate::document::Project;

struct Step {
    label: String,
    /// The project on the other side of this step.
    project: Project,
}

#[derive(Default)]
pub struct History {
    undo: VecDeque<Step>,
    redo: Vec<Step>,
}

impl History {
    /// Remember the project as it was before a change. Whatever was undone is gone.
    pub fn record(&mut self, label: String, before: Project) {
        self.redo.clear();
        self.undo.push_back(Step {
            label,
            project: before,
        });
        if self.undo.len() > MAX_HISTORY {
            self.undo.pop_front();
        }
    }

    pub fn undo(&mut self, project: &mut Project) -> Option<String> {
        let mut step = self.undo.pop_back()?;
        std::mem::swap(project, &mut step.project);
        let label = step.label.clone();
        self.redo.push(step);
        Some(label)
    }

    pub fn redo(&mut self, project: &mut Project) -> Option<String> {
        let mut step = self.redo.pop()?;
        std::mem::swap(project, &mut step.project);
        let label = step.label.clone();
        self.undo.push_back(step);
        Some(label)
    }

    /// Every project remembered, for what is not a step of its own.
    pub fn projects_mut(&mut self) -> impl Iterator<Item = &mut Project> {
        let steps = self.undo.iter_mut().chain(&mut self.redo);
        steps.map(|step| &mut step.project)
    }

    pub fn undo_steps(&self) -> usize {
        self.undo.len()
    }

    pub fn redo_steps(&self) -> usize {
        self.redo.len()
    }
}
