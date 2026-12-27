//! The switch, address and token for agents, and watching a batch being built.

use std::sync::Arc;

use tauri::State;
use tauri::ipc::Response;
use voxed_core::editor::Version;
use voxed_core::mesh::to_buffers;
use voxed_mcp::shared::Shared;

use super::Answer;
use crate::agents::{Agents, Status};

#[tauri::command]
pub async fn agent_status(agents: State<'_, Agents>) -> Answer<Status> {
    Ok(agents.status().await)
}

#[tauri::command]
pub async fn switch_agents(agents: State<'_, Agents>, on: bool) -> Answer<Status> {
    Ok(agents.switch(on).await?)
}

#[tauri::command]
pub async fn renew_agent_token(agents: State<'_, Agents>) -> Answer<Status> {
    Ok(agents.renew_token().await?)
}

/// The model partway through a batch, laid out as in `model_mesh`. Empty when something newer
/// has happened, or when that state cannot be drawn.
#[tauri::command(async)]
pub fn replay_mesh(shared: State<'_, Arc<Shared>>, number: u64, step: usize) -> Response {
    // Built outside the lock, so that nobody waits for it.
    let version = shared.replayed(number, step).map(Version::of);
    let bytes = version.and_then(|version| {
        let version = version.ok()?;
        let meshes = version.meshes().ok()?;
        Some(to_buffers(meshes, &version.project.palette))
    });
    Response::new(bytes.unwrap_or_default())
}
