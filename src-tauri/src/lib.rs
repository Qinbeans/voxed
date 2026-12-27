//! The window's side of VoxEd: Tauri commands around one `voxed_core` session.
//!
//! Nothing is edited here or in the frontend. Both only ask the core. The session is shared
//! with the MCP server in [`agents`], so agents work on the project the window has open, and
//! the window is sent an event for each of their changes.

mod agents;
mod commands;
mod snapshot;
mod state;

pub use state::first_session;

use std::sync::Arc;

use tauri::{AppHandle, Emitter as _, Manager as _};
use voxed_core::session::Session;
use voxed_mcp::shared::Shared;

use agents::Agents;

/// Sent to the window with a [`voxed_mcp::shared::AgentChange`].
const AGENT_CHANGE: &str = "agent-change";

/// # Panics
/// When the window system or WebKit cannot be started, for which there is no way to go on.
pub fn run(session: Session) {
    tauri::Builder::default()
        .plugin(
            tauri_plugin_log::Builder::new()
                .level(log::LevelFilter::Info)
                // It could mention what is in a request.
                .level_for("rmcp", log::LevelFilter::Warn)
                .build(),
        )
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| set_up(app.handle(), session))
        .invoke_handler(tauri::generate_handler![
            commands::agents::agent_status,
            commands::agents::switch_agents,
            commands::agents::renew_agent_token,
            commands::agents::replay_mesh,
            commands::editing::apply,
            commands::editing::try_out,
            commands::editing::finish_trial,
            commands::editing::undo,
            commands::editing::redo,
            commands::files::new_project,
            commands::files::open_project,
            commands::files::save_project,
            commands::files::export_model,
            commands::looking::snapshot,
            commands::looking::model_mesh,
            commands::looking::motion,
            commands::looking::shape_at,
        ])
        .run(tauri::generate_context!())
        .expect("VoxEd could not start its window");
}

fn set_up(app: &AppHandle, session: Session) -> Result<(), Box<dyn std::error::Error>> {
    let window = app.clone();
    let shared = Arc::new(Shared::watched(session, move |change| {
        // The window may be closing.
        if let Err(error) = window.emit(AGENT_CHANGE, change) {
            log::warn!("the window could not be told of an agent's change: {error}");
        }
    }));
    let agents = Agents::new(Arc::clone(&shared), &app.path().app_config_dir()?)?;
    app.manage(shared);
    // Before the window asks. Without agents, everything else still works.
    if let Err(error) = tauri::async_runtime::block_on(agents.resume()) {
        log::error!("{error}");
    }
    app.manage(agents);
    Ok(())
}
