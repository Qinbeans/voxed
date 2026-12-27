//! Reading the project, for the panels and the 3D view.

use tauri::State;
use tauri::ipc::Response;
use voxed_core::mesh::to_buffers;
use voxed_core::shapes::Cell;
use voxed_core::voxels;

use super::Answer;
use crate::snapshot::Snapshot;
use crate::state::AppSession;

#[tauri::command(async)]
pub fn snapshot(state: State<'_, AppSession>) -> Answer<Snapshot> {
    Ok(state.with(|session| Snapshot::of(session))?)
}

/// The model as raw bytes; `voxed_core::mesh::to_buffers` says how they are laid out.
#[tauri::command(async)]
pub fn model_mesh(state: State<'_, AppSession>) -> Answer<Response> {
    let bytes = state.with(|session| {
        let editor = session.editor()?;
        let mesh = editor.mesh()?;
        Ok::<_, voxed_core::Error>(to_buffers(mesh, &editor.project().palette))
    });
    Ok(Response::new(bytes?))
}

/// The id of the shape seen in a cell, for clicking on it.
#[tauri::command(async)]
pub fn shape_at(state: State<'_, AppSession>, cell: Cell) -> Answer<Option<String>> {
    let id = state.with(|session| {
        let project = session.editor()?.project();
        let shape = voxels::shape_at(project, cell);
        Ok::<_, voxed_core::Error>(shape.map(|shape| shape.id.clone()))
    });
    Ok(id?)
}
