//! An open project: its voxels, its history, and whether it needs saving.

mod history;

use crate::config::limits::MAX_BATCH;
use crate::document::Project;
use crate::error::{Error, Result, list};
use crate::operations::{Operation, apply};
use crate::voxels::{Built, build};
use history::History;

pub struct Editor {
    project: Project,
    built: Built,
    history: History,
    /// The project as last saved; `None` when it never was.
    saved: Option<Project>,
}

impl Editor {
    /// A project that is not on disk yet.
    pub fn new(project: Project) -> Result<Self> {
        project.check()?;
        Ok(Self {
            built: build(&project)?,
            project,
            history: History::default(),
            saved: None,
        })
    }

    /// A project just read from disk.
    pub fn opened(project: Project) -> Result<Self> {
        let mut editor = Self::new(project)?;
        editor.mark_saved();
        Ok(editor)
    }

    pub fn project(&self) -> &Project {
        &self.project
    }

    pub fn built(&self) -> &Built {
        &self.built
    }

    pub fn mark_saved(&mut self) {
        self.saved = Some(self.project.clone());
    }

    pub fn is_unsaved(&self) -> bool {
        self.saved.as_ref() != Some(&self.project)
    }

    /// Carry out operations together or not at all, as one undo step. Returns the ids of the
    /// shapes they were about, without repeats.
    pub fn apply(&mut self, operations: &[Operation]) -> Result<Vec<String>> {
        if !(1..=MAX_BATCH).contains(&operations.len()) {
            return Err(Error::invalid(format!(
                "a batch holds 1 to {MAX_BATCH} operations, not {}",
                operations.len()
            )));
        }
        let mut project = self.project.clone();
        let mut touched: Vec<String> = Vec::new();
        for (number, operation) in operations.iter().enumerate() {
            let result = apply(&mut project, operation);
            let id = result.map_err(|error| match operations.len() {
                1 => error,
                _ => error.within(format!(
                    "operation {} of {} ({}), so none were applied",
                    number + 1,
                    operations.len(),
                    operation.name()
                )),
            })?;
            touched.extend(id);
        }
        project.check()?;
        let built = build(&project)?;

        // An id may have been removed or renamed later in the same batch.
        let mut ids: Vec<String> = Vec::new();
        for id in touched {
            if !ids.contains(&id) && project.shape(&id).is_ok() {
                ids.push(id);
            }
        }
        let before = std::mem::replace(&mut self.project, project);
        self.history.record(label(operations), before);
        self.built = built;
        Ok(ids)
    }

    /// Go back up to `steps` changes. Returns what was undone, latest first.
    pub fn undo(&mut self, steps: usize) -> Result<Vec<String>> {
        self.travel(steps, History::undo, "undo")
    }

    /// Bring back up to `steps` undone changes.
    pub fn redo(&mut self, steps: usize) -> Result<Vec<String>> {
        self.travel(steps, History::redo, "redo")
    }

    pub fn undo_steps(&self) -> usize {
        self.history.undo_steps()
    }

    pub fn redo_steps(&self) -> usize {
        self.history.redo_steps()
    }

    fn travel(
        &mut self,
        steps: usize,
        step: fn(&mut History, &mut Project) -> Option<String>,
        what: &str,
    ) -> Result<Vec<String>> {
        if steps == 0 {
            return Err(Error::invalid("steps must be at least 1"));
        }
        let mut labels = Vec::new();
        while labels.len() < steps {
            let Some(label) = step(&mut self.history, &mut self.project) else {
                break;
            };
            labels.push(label);
        }
        if labels.is_empty() {
            return Err(Error::conflict(format!("there is nothing to {what}")));
        }
        self.built = build(&self.project)?;
        Ok(labels)
    }
}

/// What a step is called in the history.
fn label(operations: &[Operation]) -> String {
    let mut names: Vec<&str> = operations.iter().map(Operation::name).collect();
    let count = names.len();
    names.dedup();
    match count {
        1 => names[0].to_owned(),
        _ => format!("batch of {count}: {}", list(names)),
    }
}
