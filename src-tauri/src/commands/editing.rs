//! Changing the project. Operations are the same JSON as in the MCP server's `batch`.

use serde_json::Value;
use tauri::State;
use voxed_core::Result;
use voxed_core::operations::Operation;
use voxed_core::session::Session;

use super::Answer;
use crate::snapshot::Snapshot;
use crate::state::AppSession;

fn change(state: &AppSession, work: impl FnOnce(&mut Session) -> Result<()>) -> Answer<Snapshot> {
    let snapshot = state.with(|session| {
        work(session)?;
        Snapshot::of(session)
    });
    Ok(snapshot?)
}

/// Make changes, together or not at all, as one undo step.
#[tauri::command(async)]
pub fn apply(state: State<'_, AppSession>, operations: Vec<Value>) -> Answer<Snapshot> {
    let operations = Operation::read_all(operations)?;
    change(&state, |session| session.apply(&operations).map(|_| ()))
}

/// Show changes while something is dragged, each time from where the drag began.
#[tauri::command(async)]
pub fn try_out(state: State<'_, AppSession>, operations: Vec<Value>) -> Answer<Snapshot> {
    let operations = Operation::read_all(operations)?;
    change(&state, |session| session.try_out(&operations))
}

/// End a drag: keep it as one undo step, or put everything back.
#[tauri::command(async)]
pub fn finish_trial(state: State<'_, AppSession>, keep: bool) -> Answer<Snapshot> {
    change(&state, |session| session.finish_trial(keep))
}

#[tauri::command(async)]
pub fn undo(state: State<'_, AppSession>) -> Answer<Snapshot> {
    change(&state, |session| session.undo(1).map(|_| ()))
}

#[tauri::command(async)]
pub fn redo(state: State<'_, AppSession>) -> Answer<Snapshot> {
    change(&state, |session| session.redo(1).map(|_| ()))
}
