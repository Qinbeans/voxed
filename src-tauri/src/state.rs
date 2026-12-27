//! Opening projects for the window, and errors as it gets them.

use std::path::Path;

use serde::Serialize;
use voxed_core::session::Session;
use voxed_core::{Error, Result};

/// An error as the frontend gets it.
#[derive(Debug, Serialize)]
pub struct CommandError {
    pub code: &'static str,
    pub message: String,
}

impl From<Error> for CommandError {
    fn from(error: Error) -> Self {
        Self {
            code: error.kind.code(),
            message: error.message,
        }
    }
}

/// The project given on the command line, or an untitled one that is in no folder yet.
pub fn first_session(given: Option<&Path>) -> Result<Session> {
    let Some(path) = given else {
        return Session::without_folder();
    };
    open(path)
}

/// Open a project, in the folder it is in.
pub fn open(path: &Path) -> Result<Session> {
    let (folder, name) = split(path)?;
    let mut session = Session::new(folder)?;
    session.open(name, false)?;
    Ok(session)
}

/// The folder a file is in, and its name.
pub fn split(path: &Path) -> Result<(&Path, &str)> {
    let name = path.file_name().and_then(|name| name.to_str());
    let name = name.ok_or_else(|| Error::invalid(format!("{path:?} is not a file name")))?;
    let folder = path
        .parent()
        .filter(|folder| !folder.as_os_str().is_empty());
    Ok((folder.unwrap_or(Path::new(".")), name))
}
