//! New, open, save and export. Dialogs are opened here, so the frontend never handles a path
//! and cannot ask for one the person did not choose.
//!
//! The commands with a dialog answer `None` when it was cancelled.

use std::path::PathBuf;
use std::sync::Arc;

use tauri::{AppHandle, State, Wry};
use tauri_plugin_dialog::{DialogExt as _, FileDialogBuilder};
use voxed_core::Error;
use voxed_core::export::{Choice, VOX_EXTENSION};
use voxed_core::files::PROJECT_EXTENSION;
use voxed_core::session::Exported;
use voxed_mcp::shared::Shared;

use super::Answer;
use crate::snapshot::Snapshot;
use crate::state::{open, split};

/// `discard` is the person's answer to the question about unsaved changes.
#[tauri::command(async)]
pub fn new_project(state: State<'_, Arc<Shared>>, discard: bool) -> Answer<Snapshot> {
    let snapshot = state.opened_by_person(|session| {
        session.create_untitled(discard)?;
        Snapshot::of(session)
    });
    Ok(snapshot?)
}

#[tauri::command(async)]
pub fn open_project(
    app: AppHandle,
    state: State<'_, Arc<Shared>>,
    discard: bool,
) -> Answer<Option<Snapshot>> {
    if !discard && state.with(|session| session.has_unsaved_changes()) {
        return Err(unsaved().into());
    }
    let picked = dialog(&app, &state)
        .set_title("Open a project")
        // A filter goes by the last extension only; the core checks the whole name.
        .add_filter("VoxEd project", &["json"])
        .blocking_pick_file();
    let Some(path) = picked.and_then(|path| path.into_path().ok()) else {
        return Ok(None);
    };
    let opened = open(&path)?;
    let snapshot = Snapshot::of(&opened)?;
    // An agent may have changed the project while the dialog was open.
    state.opened_by_person(|session| {
        if session.has_unsaved_changes() && !discard {
            return Err(unsaved());
        }
        *session = opened;
        Ok(())
    })?;
    Ok(Some(snapshot))
}

/// Saves where the project is, or asks where when it has no file yet or `choose` is set.
#[tauri::command(async)]
pub fn save_project(
    app: AppHandle,
    state: State<'_, Arc<Shared>>,
    choose: bool,
) -> Answer<Option<Snapshot>> {
    let project = state.with(|session| session.describe())?;
    if project.file.is_none() || choose {
        let Some(path) = ask_where(&app, &state, &project.name, PROJECT_EXTENSION)? else {
            return Ok(None);
        };
        let (folder, name) = split(&path)?;
        state.with(|session| session.save_in(folder, name))?;
    } else {
        state.with(|session| session.save(None, false))?;
    }
    Ok(Some(state.with(|session| Snapshot::of(session))?))
}

#[tauri::command(async)]
pub fn export_model(app: AppHandle, state: State<'_, Arc<Shared>>) -> Answer<Option<Exported>> {
    let name = state.with(|session| session.describe())?.name;
    let Some(path) = ask_where(&app, &state, &name, VOX_EXTENSION)? else {
        return Ok(None);
    };
    let (folder, file) = split(&path)?;
    Ok(Some(state.with(|session| {
        session.export_to(folder, file, &Choice::Whole)
    })?))
}

fn unsaved() -> Error {
    Error::conflict("the project has unsaved changes, so it stays open")
}

/// A dialog that starts where the project is, or at home when it is nowhere yet.
fn dialog(app: &AppHandle, state: &Shared) -> FileDialogBuilder<Wry> {
    let folder = state.with(|session| session.folder().map(ToOwned::to_owned));
    let builder = app.dialog().file();
    match folder.or_else(std::env::home_dir) {
        Some(folder) => builder.set_directory(folder),
        None => builder,
    }
}

fn ask_where(
    app: &AppHandle,
    state: &Shared,
    name: &str,
    extension: &str,
) -> Answer<Option<PathBuf>> {
    let picked = dialog(app, state)
        .set_file_name(format!("{name}{extension}"))
        .blocking_save_file();
    let Some(path) = picked.and_then(|path| path.into_path().ok()) else {
        return Ok(None);
    };
    Ok(Some(with_extension(path, extension)?))
}

/// Add the extension if it was left out. The dialog asked before replacing the file it was
/// given, but not about this one, so it must not exist.
fn with_extension(path: PathBuf, extension: &str) -> voxed_core::Result<PathBuf> {
    if path.to_string_lossy().ends_with(extension) {
        return Ok(path);
    }
    let mut longer = path.into_os_string();
    longer.push(extension);
    let longer = PathBuf::from(longer);
    if longer.symlink_metadata().is_ok() {
        return Err(Error::conflict(format!(
            "{} already exists: choose it by its whole name to replace it",
            longer.display()
        )));
    }
    Ok(longer)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extensions_are_added_but_never_replace_a_file_unasked() {
        let folder = tempfile::tempdir().unwrap();
        let given = folder.path().join("crate");
        let whole = folder.path().join("crate.vox");
        assert_eq!(with_extension(given.clone(), ".vox").unwrap(), whole);
        std::fs::write(&whole, "").unwrap();
        assert!(with_extension(given, ".vox").is_err());
        assert_eq!(with_extension(whole.clone(), ".vox").unwrap(), whole);
    }
}
