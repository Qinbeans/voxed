//! The one folder VoxEd may read and write in.
//!
//! Every path an agent gives goes through here. The folder is held open and paths are opened
//! relative to it by `cap-std`, which refuses to leave it at every step of the way, so `..`,
//! symlinks and folders swapped during the call cannot lead out.

use std::io::{ErrorKind, Read as _};
use std::path::{Component, Path, PathBuf};

use cap_std::ambient_authority;
use cap_std::fs::Dir;

use crate::error::{Error, Kind, Result};

pub struct Workspace {
    root: PathBuf,
    folder: Dir,
}

impl Workspace {
    pub fn open(root: &Path) -> Result<Self> {
        let shown = root.display();
        let open = || {
            let root = root.canonicalize()?;
            let folder = Dir::open_ambient_dir(&root, ambient_authority())?;
            Ok(Self { root, folder })
        };
        open().map_err(|error: std::io::Error| {
            Error::file(format!("cannot open the folder {shown}: {error}"))
        })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Check a path as given and return it relative to the root. It must end in `extension`,
    /// so that no tool can be talked into overwriting some other kind of file.
    pub fn resolve(&self, given: &str, extension: &str) -> Result<PathBuf> {
        let given_path = Path::new(given);
        let relative = if given_path.is_absolute() {
            given_path
                .strip_prefix(&self.root)
                .map_err(|_| self.outside(given))?
        } else {
            given_path
        };
        let mut clean = PathBuf::new();
        for component in relative.components() {
            match component {
                Component::Normal(name) => clean.push(name),
                Component::CurDir => {}
                _ => return Err(self.outside(given)),
            }
        }
        let name = clean.file_name().map(|name| name.to_string_lossy());
        let named = name.is_some_and(|name| name.len() > extension.len());
        if !named || !given.ends_with(extension) || given.contains('\0') {
            return Err(Error::invalid(format!(
                "{given:?} is not allowed here: give a file name ending in {extension}, such \
                 as \"models/crate{extension}\""
            )));
        }
        Ok(clean)
    }

    /// The whole path of a resolved one, for showing.
    pub fn absolute(&self, path: &Path) -> PathBuf {
        self.root.join(path)
    }

    pub fn exists(&self, path: &Path) -> bool {
        self.folder.symlink_metadata(path).is_ok()
    }

    pub fn read_text(&self, path: &Path, most: u64) -> Result<String> {
        let shown = path.display();
        let failed = |error| self.failed("read", path, error);
        let about = self.folder.metadata(path).map_err(failed)?;
        // Opening a pipe would wait for ever.
        if !about.is_file() {
            return Err(Error::file(format!("{shown} is not a file")));
        }
        let mut bytes = Vec::new();
        let file = self.folder.open(path).map_err(failed)?;
        file.take(most + 1)
            .read_to_end(&mut bytes)
            .map_err(failed)?;
        if bytes.len() as u64 > most {
            return Err(Error::too_large(format!(
                "{shown} is larger than the {most} bytes allowed"
            )));
        }
        String::from_utf8(bytes).map_err(|_| Error::file(format!("{shown} is not UTF-8 text")))
    }

    /// Write a file whole or not at all, making the folders it sits in. Says whether it
    /// replaced one.
    pub fn write(&self, path: &Path, bytes: &[u8]) -> Result<bool> {
        let failed = |error| self.failed("write", path, error);
        if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
            self.folder.create_dir_all(parent).map_err(failed)?;
        }
        let replaces = match self.folder.symlink_metadata(path) {
            Ok(about) if about.is_file() => true,
            Ok(_) => {
                return Err(Error::conflict(format!(
                    "{} is a link or a folder, and is left alone; use another name",
                    path.display()
                )));
            }
            Err(error) if error.kind() == ErrorKind::NotFound => false,
            Err(error) => return Err(failed(error)),
        };
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let beside = path.with_file_name(format!(".{name}.{}.tmp", std::process::id()));
        let written = self
            .folder
            .write(&beside, bytes)
            .and_then(|()| self.folder.rename(&beside, &self.folder, path));
        if let Err(error) = written {
            // Best effort: the first error is the one worth reporting.
            let _ = self.folder.remove_file(&beside);
            return Err(failed(error));
        }
        Ok(replaces)
    }

    fn outside(&self, given: &str) -> Error {
        Error::new(
            Kind::OutsideFolder,
            format!(
                "{given:?} is outside the folder VoxEd may use: give a path inside {}, without \
                 '..'",
                self.root.display()
            ),
        )
    }

    fn failed(&self, what: &str, path: &Path, error: std::io::Error) -> Error {
        let shown = path.display();
        match error.kind() {
            ErrorKind::NotFound => {
                Error::not_found(format!("there is no {shown} in {}", self.root.display()))
            }
            // What cap-std answers when a link leads out.
            ErrorKind::PermissionDenied => Error::new(
                Kind::OutsideFolder,
                format!(
                    "cannot {what} {shown}: either it leads out of {} through a link, or you \
                     lack permission ({error})",
                    self.root.display()
                ),
            ),
            _ => Error::file(format!("cannot {what} {shown}: {error}")),
        }
    }
}
