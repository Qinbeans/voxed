//! The window's side of VoxEd: Tauri commands around one `voxed_core` session.
//!
//! Nothing is edited here or in the frontend. Both only ask the core, which the MCP server
//! uses too, so the two cannot disagree. The session is shared, so that the server can later
//! work on the project the window has open.

mod commands;
mod snapshot;
mod state;

pub use state::first_session;

use voxed_core::session::Session;

use state::AppSession;

/// # Panics
/// When the window system or WebKit cannot be started, for which there is no way to go on.
pub fn run(session: Session) {
    tauri::Builder::default()
        .plugin(
            tauri_plugin_log::Builder::new()
                .level(log::LevelFilter::Info)
                .build(),
        )
        .plugin(tauri_plugin_dialog::init())
        .manage(AppSession::new(session))
        .invoke_handler(tauri::generate_handler![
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
            commands::looking::shape_at,
        ])
        .run(tauri::generate_context!())
        .expect("VoxEd could not start its window");
}
