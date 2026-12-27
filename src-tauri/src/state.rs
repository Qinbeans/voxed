//! The project the window has open.

use std::path::Path;
use std::sync::{Mutex, PoisonError};

use serde::Serialize;
use voxed_core::session::Session;
use voxed_core::{Error, Result};

/// Shared by every command, one at a time.
pub struct AppSession(Mutex<Session>);

impl AppSession {
    pub fn new(session: Session) -> Self {
        Self(Mutex::new(session))
    }

    /// Projects are replaced whole, so a session left by a panic is still sound.
    pub fn with<T>(&self, work: impl FnOnce(&mut Session) -> T) -> T {
        work(&mut self.0.lock().unwrap_or_else(PoisonError::into_inner))
    }
}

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

/// The project given on the command line, or an untitled one.
pub fn first_session(given: Option<&Path>) -> Result<Session> {
    let Some(path) = given else {
        let home = std::env::home_dir().unwrap_or_else(|| ".".into());
        let mut session = Session::new(&home)?;
        session.create_untitled(false)?;
        return Ok(session);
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
