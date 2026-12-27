//! An open project: its voxels, its history, and whether it needs saving.

mod history;
mod version;

use std::collections::HashSet;

use crate::config::limits::MAX_BATCH;
use crate::document::Project;
use crate::error::{Error, Result, list};
use crate::operations::{Operation, Touched, apply};
use crate::voxels::Built;
use history::History;

pub use history::Author;
pub use version::Version;

pub struct Editor {
    current: Version,
    /// What a person is dragging, on top of `current`.
    trial: Option<Trial>,
    history: History,
    /// The project as last saved; `None` when it never was.
    saved: Option<Project>,
}

/// Changes that are shown but not made yet.
struct Trial {
    operations: Vec<Operation>,
    shown: Version,
}

impl Editor {
    /// A project that is not on disk yet.
    pub fn new(project: Project) -> Result<Self> {
        Ok(Self {
            current: Version::of(project)?,
            trial: None,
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

    /// The project without a drag that is still going on.
    pub fn current(&self) -> &Version {
        &self.current
    }

    /// The project as the window shows it, a drag included.
    pub fn shown(&self) -> &Version {
        self.trial
            .as_ref()
            .map_or(&self.current, |trial| &trial.shown)
    }

    pub fn is_dragging(&self) -> bool {
        self.trial.is_some()
    }

    pub fn project(&self) -> &Project {
        &self.current.project
    }

    pub fn built(&self) -> &Built {
        &self.current.built
    }

    pub fn mark_saved(&mut self) {
        self.saved = Some(self.current.project.clone());
    }

    /// Give the project a name for good: undoing does not bring the old one back.
    pub fn rename(&mut self, name: &str) -> Result<()> {
        let mut renamed = self.current.project.clone();
        renamed.name = name.to_owned();
        renamed.check()?;
        self.current.project = renamed;
        let trial = self.trial.iter_mut().map(|trial| &mut trial.shown.project);
        for project in self.history.projects_mut().chain(trial) {
            project.name = name.to_owned();
        }
        Ok(())
    }

    pub fn is_unsaved(&self) -> bool {
        self.saved.as_ref() != Some(&self.current.project)
    }

    /// Carry out operations together or not at all, as one undo step. Returns the
    /// shapes they were about, as far as they are still there, without repeats.
    pub fn apply(&mut self, by: Author, operations: &[Operation]) -> Result<Touched> {
        let next = Next::after(&self.current.project, operations)?;
        let before = std::mem::replace(&mut self.current, next.version);
        self.history.record(by, label(operations), before.project);
        self.carry_trial_over();
        Ok(next.touched)
    }

    /// Show what operations would do, while a handle is being dragged. Each trial starts again
    /// from the project without the last one, and none is a step in the history until
    /// [`Self::finish_trial`].
    pub fn try_out(&mut self, operations: &[Operation]) -> Result<()> {
        let next = Next::after(&self.current.project, operations)?;
        self.trial = Some(Trial {
            operations: operations.to_vec(),
            shown: next.version,
        });
        Ok(())
    }

    /// Make what the last trial showed, as one undo step, or drop it.
    pub fn finish_trial(&mut self, keep: bool) {
        let Some(trial) = self.trial.take().filter(|_| keep) else {
            return;
        };
        if trial.shown.project != self.current.project {
            let before = std::mem::replace(&mut self.current, trial.shown);
            self.history
                .record(Author::Person, "drag".to_owned(), before.project);
        }
    }

    /// Somebody changed the project during a drag: go on dragging in the new one. If the drag
    /// is no longer possible there, because its shape is gone, it ends.
    fn carry_trial_over(&mut self) {
        self.trial = self.trial.take().and_then(|trial| {
            let next = Next::after(&self.current.project, &trial.operations).ok()?;
            Some(Trial {
                shown: next.version,
                ..trial
            })
        });
    }

    /// Go back up to `steps` changes. Returns what was undone, latest first.
    ///
    /// A person may take back anything. An agent stops at the first change that a person
    /// made: it cannot know whether that is still wanted.
    pub fn undo(&mut self, by: Author, steps: usize) -> Result<Vec<String>> {
        self.travel(steps, "undo", |history, project| {
            let theirs = by == Author::Agent && history.next_undo()?.by == Author::Person;
            Some(if theirs {
                Err(Error::conflict(
                    "the last change was made by the person in the window, so it is theirs to \
                     undo: change what you made with an edit instead, or ask them",
                ))
            } else {
                Ok(history.undo(by, project)?)
            })
        })
    }

    /// Bring back up to `steps` undone changes. An agent cannot bring back what a person undid.
    pub fn redo(&mut self, by: Author, steps: usize) -> Result<Vec<String>> {
        self.travel(steps, "redo", |history, project| {
            let theirs = by == Author::Agent && history.next_redo()?.by == Author::Person;
            Some(if theirs {
                Err(Error::conflict(
                    "the person in the window undid this, so they do not want it: ask them \
                     before making it again",
                ))
            } else {
                Ok(history.redo(project)?)
            })
        })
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
        what: &str,
        step: impl Fn(&mut History, &mut Project) -> Option<Result<String>>,
    ) -> Result<Vec<String>> {
        if steps == 0 {
            return Err(Error::invalid("steps must be at least 1"));
        }
        let mut project = self.current.project.clone();
        let mut labels = Vec::new();
        while labels.len() < steps {
            match step(&mut self.history, &mut project) {
                Some(Ok(label)) => labels.push(label),
                Some(Err(refused)) if labels.is_empty() => return Err(refused),
                Some(Err(_)) | None => break,
            }
        }
        if labels.is_empty() {
            return Err(Error::conflict(format!("there is nothing to {what}")));
        }
        self.current = Version::of(project)?;
        self.carry_trial_over();
        Ok(labels)
    }
}

/// A project after some operations, before anything depends on it.
struct Next {
    version: Version,
    touched: Touched,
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
        let mut touched = Touched::default();
        for (number, operation) in operations.iter().enumerate() {
            let result = apply(&mut project, operation);
            let some = result.map_err(|error| match operations.len() {
                1 => error,
                _ => error.within(format!(
                    "operation {} of {} ({}), so none were applied",
                    number + 1,
                    operations.len(),
                    operation.name()
                )),
            })?;
            touched.ids.extend(some.ids);
            touched.moved.extend(some.moved);
            touched.arrivals.extend(some.arrivals);
            touched.became_voxels.extend(some.became_voxels);
        }

        // An id may have been removed or renamed later in the same batch.
        let there: HashSet<&str> = project.shapes().map(|shape| shape.id.as_str()).collect();
        let mut seen = HashSet::new();
        let mut keep = |id: &String| there.contains(id.as_str()) && seen.insert(id.clone());
        touched.ids.retain(&mut keep);
        touched.moved.retain(&mut keep);
        touched
            .became_voxels
            .retain(|id| there.contains(id.as_str()));
        Ok(Self {
            version: Version::of(project)?,
            touched,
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
