//! What is remembered from one time to the next, in a file only the person can read.

use std::fs::{self, File, OpenOptions};
use std::io::{ErrorKind, Write as _};
use std::os::unix::fs::OpenOptionsExt as _;
use std::path::Path;

use serde::{Deserialize, Serialize};
use voxed_core::Result;
use voxed_mcp::http::Token;

const ONLY_OWNER: u32 = 0o600;

pub struct Settings {
    pub enabled: bool,
    pub token: Token,
}

#[derive(Serialize, Deserialize)]
struct Stored {
    enabled: bool,
    token: String,
}

impl Settings {
    /// Off, with a new token, if there is no file yet or it makes no sense.
    pub fn read(file: &Path) -> Result<Self> {
        let stored = fs::read(file).ok();
        let stored = stored.and_then(|text| serde_json::from_slice::<Stored>(&text).ok());
        let known = stored.and_then(|stored| {
            Some(Self {
                enabled: stored.enabled,
                token: Token::parse(&stored.token)?,
            })
        });
        match known {
            Some(settings) => Ok(settings),
            None => Ok(Self {
                enabled: false,
                token: Token::random()?,
            }),
        }
    }

    /// Written beside it and then moved there, so it is never half a file, and never one that
    /// others could read for a moment.
    pub fn write(&self, file: &Path) -> std::io::Result<()> {
        if let Some(folder) = file.parent() {
            fs::create_dir_all(folder)?;
        }
        let beside = file.with_extension(format!("{}.new", std::process::id()));
        let mut new = private(&beside)?;
        let stored = Stored {
            enabled: self.enabled,
            token: self.token.reveal().to_owned(),
        };
        let written = new
            .write_all(&serde_json::to_vec_pretty(&stored)?)
            .and_then(|()| fs::rename(&beside, file));
        if written.is_err() {
            let _ = fs::remove_file(&beside);
        }
        written
    }
}

/// A new file for the owner alone. One left behind by a crash is replaced.
fn private(path: &Path) -> std::io::Result<File> {
    match fs::remove_file(path) {
        Err(error) if error.kind() != ErrorKind::NotFound => return Err(error),
        _ => {}
    }
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(ONLY_OWNER)
        .open(path)
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::PermissionsExt as _;

    use super::*;

    #[test]
    fn settings_are_kept_for_the_owner_alone() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("new").join("agents.json");
        let first = Settings::read(&file).unwrap();
        assert!(!first.enabled);

        let on = Settings {
            enabled: true,
            ..first
        };
        on.write(&file).unwrap();
        on.write(&file).unwrap();
        let mode = fs::metadata(&file).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, ONLY_OWNER);
        let again = Settings::read(&file).unwrap();
        assert!(again.enabled && again.token == on.token);
        assert_eq!(fs::read_dir(file.parent().unwrap()).unwrap().count(), 1);

        fs::write(&file, r#"{"enabled": true, "token": "short"}"#).unwrap();
        assert!(!Settings::read(&file).unwrap().enabled);
    }
}
