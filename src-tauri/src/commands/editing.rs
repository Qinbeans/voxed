//! Changing the project. Operations are the same JSON as in the MCP server's `batch`.

use std::sync::Arc;

use serde_json::Value;
use tauri::State;
use voxed_core::Result;
use voxed_core::editor::Author;
use voxed_core::operations::Operation;
use voxed_core::session::Session;
use voxed_mcp::shared::Shared;

use super::Answer;
use crate::snapshot::Snapshot;

fn change(state: &Shared, work: impl FnOnce(&mut Session) -> Result<()>) -> Answer<Snapshot> {
    let snapshot = state.by_person(|session| {
        work(session)?;
        Snapshot::of(session)
    });
    Ok(snapshot?)
}

/// Make changes, together or not at all, as one undo step.
#[tauri::command(async)]
pub fn apply(state: State<'_, Arc<Shared>>, operations: Vec<Value>) -> Answer<Snapshot> {
    let mut operations = Operation::read_all(operations)?;
    change(&state, |session| {
        session.load(&mut operations)?;
        session.apply(Author::Person, &operations).map(|_| ())
    })
}

/// Show changes while something is dragged, each time from where the drag began.
#[tauri::command(async)]
pub fn try_out(state: State<'_, Arc<Shared>>, operations: Vec<Value>) -> Answer<Snapshot> {
    let operations = Operation::read_all(operations)?;
    change(&state, |session| session.try_out(&operations))
}

/// End a drag: keep it as one undo step, or put everything back.
#[tauri::command(async)]
pub fn finish_trial(state: State<'_, Arc<Shared>>, keep: bool) -> Answer<Snapshot> {
    change(&state, |session| session.finish_trial(keep))
}

#[tauri::command(async)]
pub fn undo(state: State<'_, Arc<Shared>>) -> Answer<Snapshot> {
    change(&state, |session| {
        session.undo(Author::Person, 1).map(|_| ())
    })
}

#[tauri::command(async)]
pub fn redo(state: State<'_, Arc<Shared>>) -> Answer<Snapshot> {
    change(&state, |session| {
        session.redo(Author::Person, 1).map(|_| ())
    })
}
