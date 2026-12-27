//! Reading the project, for the panels and the 3D view.

use std::sync::Arc;

use tauri::State;
use tauri::ipc::Response;
use voxed_core::mesh::to_buffers;
use voxed_core::posing::{Motion, Watched};
use voxed_core::shapes::Cell;
use voxed_core::voxels;
use voxed_mcp::shared::Shared;

use super::Answer;
use crate::snapshot::Snapshot;

#[tauri::command(async)]
pub fn snapshot(state: State<'_, Arc<Shared>>) -> Answer<Snapshot> {
    Ok(state.with(|session| Snapshot::of(session))?)
}

/// The model as raw bytes; `voxed_core::mesh::to_buffers` says how they are laid out.
#[tauri::command(async)]
pub fn model_mesh(state: State<'_, Arc<Shared>>) -> Answer<Response> {
    let bytes = state.with(|session| {
        let shown = session.editor()?.shown();
        Ok::<_, voxed_core::Error>(to_buffers(shown.meshes()?, &shown.project.palette))
    });
    Ok(Response::new(bytes?))
}

/// A pose or clip, worked out for each step it is shown in.
#[tauri::command(async)]
pub fn motion(state: State<'_, Arc<Shared>>, watched: Watched) -> Answer<Motion> {
    Ok(state.with(|session| session.motion(&watched))?)
}

/// The id of the shape seen in a cell, for clicking on it.
#[tauri::command(async)]
pub fn shape_at(state: State<'_, Arc<Shared>>, cell: Cell) -> Answer<Option<String>> {
    let id = state.with(|session| {
        let project = &session.editor()?.shown().project;
        let shape = voxels::shape_at(project, cell);
        Ok::<_, voxed_core::Error>(shape.map(|shape| shape.id.clone()))
    });
    Ok(id?)
}
