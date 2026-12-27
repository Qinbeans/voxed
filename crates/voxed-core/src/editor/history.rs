//! Undo and redo, as whole copies of the project: it is a list of shapes, so they are small.

use std::collections::VecDeque;

use crate::config::limits::MAX_HISTORY;
use crate::document::Project;

/// Who made a change. There is one history for everybody, in the order things were done.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Author {
    Person,
    Agent,
}

pub struct Step {
    pub label: String,
    /// Who made it, or who took it back once it is undone.
    pub by: Author,
    made_by: Author,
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
    pub fn record(&mut self, by: Author, label: String, before: Project) {
        self.redo.clear();
        self.undo.push_back(Step {
            label,
            by,
            made_by: by,
            project: before,
        });
        if self.undo.len() > MAX_HISTORY {
            self.undo.pop_front();
        }
    }

    pub fn next_undo(&self) -> Option<&Step> {
        self.undo.back()
    }

    pub fn next_redo(&self) -> Option<&Step> {
        self.redo.last()
    }

    pub fn undo(&mut self, by: Author, project: &mut Project) -> Option<String> {
        let mut step = self.undo.pop_back()?;
        std::mem::swap(project, &mut step.project);
        step.by = by;
        let label = step.label.clone();
        self.redo.push(step);
        Some(label)
    }

    pub fn redo(&mut self, project: &mut Project) -> Option<String> {
        let mut step = self.redo.pop()?;
        std::mem::swap(project, &mut step.project);
        step.by = step.made_by;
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
