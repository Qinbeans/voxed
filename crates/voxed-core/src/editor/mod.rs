//! An open project: its voxels, its history, and whether it needs saving.

mod history;

use std::cell::OnceCell;

use crate::config::limits::MAX_BATCH;
use crate::document::Project;
use crate::error::{Error, Result, list};
use crate::mesh::{Mesh, mesh};
use crate::operations::{Operation, apply};
use crate::voxels::{Built, build};
use history::History;

pub struct Editor {
    project: Project,
    built: Built,
    /// Made when first asked for.
    mesh: OnceCell<Result<Mesh>>,
    history: History,
    /// The project as last saved; `None` when it never was.
    saved: Option<Project>,
    /// While something is being tried out: the project as it was before.
    before_trial: Option<Project>,
}

impl Editor {
    /// A project that is not on disk yet.
    pub fn new(project: Project) -> Result<Self> {
        project.check()?;
        Ok(Self {
            built: build(&project)?,
            mesh: OnceCell::new(),
            project,
            history: History::default(),
            saved: None,
            before_trial: None,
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

    pub fn mesh(&self) -> Result<&Mesh> {
        let made = self.mesh.get_or_init(|| mesh(&self.built.grid));
        made.as_ref().map_err(Clone::clone)
    }

    pub fn mark_saved(&mut self) {
        self.saved = Some(self.project.clone());
    }

    /// Give the project a name for good: undoing does not bring the old one back.
    pub fn rename(&mut self, name: &str) -> Result<()> {
        self.finish_trial(true);
        let mut renamed = self.project.clone();
        renamed.name = name.to_owned();
        renamed.check()?;
        self.project = renamed;
        for project in self.history.projects_mut() {
            project.name = name.to_owned();
        }
        Ok(())
    }

    pub fn is_unsaved(&self) -> bool {
        self.saved.as_ref() != Some(&self.project)
    }

    /// Carry out operations together or not at all, as one undo step. Returns the ids of the
    /// shapes they were about, without repeats.
    pub fn apply(&mut self, operations: &[Operation]) -> Result<Vec<String>> {
        self.finish_trial(true);
        let next = Next::after(&self.project, operations)?;
        let before = self.replace(next.project, next.built);
        self.history.record(label(operations), before);
        Ok(next.ids)
    }

    /// Show what operations would do, while a handle is being dragged. Each trial starts again
    /// from the project as it was before the first, and none is a step in the history until
    /// [`Self::finish_trial`].
    pub fn try_out(&mut self, operations: &[Operation]) -> Result<()> {
        let start = self.before_trial.as_ref().unwrap_or(&self.project);
        let next = Next::after(start, operations)?;
        let shown = self.replace(next.project, next.built);
        self.before_trial.get_or_insert(shown);
        Ok(())
    }

    /// Keep what the last trial showed as one undo step, or go back to before it.
    pub fn finish_trial(&mut self, keep: bool) {
        let Some(before) = self.before_trial.take() else {
            return;
        };
        if !keep {
            // It was built once already, so it can be built again.
            if let Ok(built) = build(&before) {
                self.replace(before, built);
            }
        } else if before != self.project {
            self.history.record("drag".to_owned(), before);
        }
    }

    /// Returns the project there was.
    fn replace(&mut self, project: Project, built: Built) -> Project {
        self.built = built;
        self.mesh = OnceCell::new();
        std::mem::replace(&mut self.project, project)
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
        self.finish_trial(true);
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
        self.mesh = OnceCell::new();
        Ok(labels)
    }
}

/// A project after some operations, before anything depends on it.
struct Next {
    project: Project,
    built: Built,
    /// The shapes the operations were about.
    ids: Vec<String>,
}

impl Next {
    fn after(start: &Project, operations: &[Operation]) -> Result<Self> {
        if !(1..=MAX_BATCH).contains(&operations.len()) {
            return Err(Error::invalid(format!(
                "a batch holds 1 to {MAX_BATCH} operations, not {}",
                operations.len()
            )));
        }
        let mut project = start.clone();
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
        Ok(Self {
            project,
            built,
            ids,
        })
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
