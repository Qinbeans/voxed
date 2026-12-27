//! One session, used by agents and, in the window, by a person at the same time.
//!
//! Everything goes through one lock, so changes happen one after the other and never half.
//! After each change by an agent the window is told what is different; what the person did is
//! told to the agent with its next answer.

mod notes;
mod replay;

use std::sync::{Mutex, MutexGuard, PoisonError};

use serde::Serialize;
use voxed_core::document::{Difference, Project};
use voxed_core::operations::Operation;
use voxed_core::session::Session;
use voxed_core::{Error, Result};

use notes::Notes;
use replay::Replay;

/// What an agent did, for the window to show.
#[derive(Clone, Debug, Serialize)]
pub struct AgentChange {
    /// Counts the changes agents made.
    pub number: u64,
    /// The tool that was used.
    pub tool: &'static str,
    pub difference: Difference,
    /// Another project is open now, so nothing of the old one is on screen any more.
    pub opened: bool,
    /// For a batch: the shapes each step of its replay is about. See [`Shared::replayed`].
    pub steps: Vec<Vec<String>>,
}

type Watcher = Box<dyn Fn(AgentChange) + Send + Sync>;

pub struct Shared {
    state: Mutex<State>,
    /// `None` when no person is there.
    watcher: Option<Watcher>,
}

struct State {
    session: Session,
    changes: u64,
    replay: Option<Replay>,
    notes: Notes,
}

impl Shared {
    /// For agents only.
    pub fn alone(session: Session) -> Self {
        Self::new(session, None)
    }

    /// For a person in the window, who sees what agents do. `watcher` is called after each
    /// change, in their order, and must neither wait nor come back here.
    pub fn watched(
        session: Session,
        watcher: impl Fn(AgentChange) + Send + Sync + 'static,
    ) -> Self {
        Self::new(session, Some(Box::new(watcher)))
    }

    fn new(session: Session, watcher: Option<Watcher>) -> Self {
        Self {
            state: Mutex::new(State {
                session,
                changes: 0,
                replay: None,
                notes: Notes::default(),
            }),
            watcher,
        }
    }

    pub fn is_watched(&self) -> bool {
        self.watcher.is_some()
    }

    /// Look at the session, or do what is no change to the project.
    pub fn with<T>(&self, work: impl FnOnce(&mut Session) -> T) -> T {
        work(&mut self.lock().session)
    }

    /// Something the person does. Agents hear of it if it changed the project.
    pub fn by_person<T>(&self, work: impl FnOnce(&mut Session) -> Result<T>) -> Result<T> {
        let mut state = self.lock();
        let before = project(&state.session);
        let done = work(&mut state.session)?;
        if let Some((before, after)) = before.zip(project(&state.session)) {
            state.notes.changed(&Difference::between(&before, &after));
        }
        Ok(done)
    }

    /// The person opened or started another project.
    pub fn opened_by_person<T>(&self, work: impl FnOnce(&mut Session) -> Result<T>) -> Result<T> {
        let mut state = self.lock();
        let done = work(&mut state.session)?;
        state.replay = None;
        if let Some(project) = project(&state.session) {
            state.notes.opened(&project.name);
        }
        Ok(done)
    }

    /// Something an agent does to the project that is open. `operations` are what it consists
    /// of, if it does, so that it can be replayed.
    pub fn by_agent<T>(
        &self,
        tool: &'static str,
        operations: &[Operation],
        work: impl FnOnce(&mut Session) -> Result<T>,
    ) -> Result<T> {
        let mut state = self.lock();
        let Some(watcher) = &self.watcher else {
            return work(&mut state.session);
        };
        let before = project(&state.session);
        let done = work(&mut state.session)?;
        if let Some((before, after)) = before.zip(project(&state.session)) {
            let difference = Difference::between(&before, &after);
            state.replay = Replay::of(before, operations);
            let steps = state.replay.as_ref().map(Replay::steps);
            watcher(state.change(tool, difference, false, steps.unwrap_or_default()));
        }
        Ok(done)
    }

    /// An agent opens or starts another project. Unsaved work in the window is never thrown
    /// away for it, whatever the agent asks: `work` is told whether it may discard.
    pub fn opened_by_agent<T>(
        &self,
        tool: &'static str,
        discard: bool,
        work: impl FnOnce(&mut Session, bool) -> Result<T>,
    ) -> Result<T> {
        let mut state = self.lock();
        let Some(watcher) = &self.watcher else {
            return work(&mut state.session, discard);
        };
        if state.session.has_unsaved_changes() {
            return Err(Error::conflict(
                "the project in the window has unsaved changes, and the person there may want \
                 them: use save_project first, or ask them. discard does not work here",
            ));
        }
        let done = work(&mut state.session, false)?;
        state.replay = None;
        watcher(state.change(tool, Difference::default(), true, Vec::new()));
        Ok(done)
    }

    /// The project partway through the batch of change `number`, to show it being built up.
    /// `None` when something newer has happened.
    pub fn replayed(&self, number: u64, step: usize) -> Option<Project> {
        let state = self.lock();
        let replay = state.replay.as_ref().filter(|_| state.changes == number)?;
        replay.project(step)
    }

    /// What the person did since an agent last asked.
    pub fn take_notes(&self) -> Vec<String> {
        self.lock().notes.take()
    }

    /// A session is only ever replaced whole, so one left by a panic is still sound.
    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl State {
    fn change(
        &mut self,
        tool: &'static str,
        difference: Difference,
        opened: bool,
        steps: Vec<Vec<String>>,
    ) -> AgentChange {
        self.changes += 1;
        AgentChange {
            number: self.changes,
            tool,
            difference,
            opened,
            steps,
        }
    }
}

fn project(session: &Session) -> Option<Project> {
    let editor = session.editor().ok()?;
    Some(editor.project().clone())
}
