//! Other project files, read for the parts in them.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;

use crate::config::limits::MAX_PROJECT_BYTES;
use crate::document::Project;
use crate::error::Result;
use crate::files::{PROJECT_EXTENSION, Workspace, from_text};

/// Reads each file once, and all of them together no larger than one project may be, so that a
/// long batch cannot fill the memory.
pub struct Library {
    projects: BTreeMap<PathBuf, Arc<Project>>,
    left: u64,
}

impl Default for Library {
    fn default() -> Self {
        Self {
            projects: BTreeMap::new(),
            left: MAX_PROJECT_BYTES,
        }
    }
}

impl Library {
    pub fn read(&mut self, workspace: &Workspace, file: &str) -> Result<Arc<Project>> {
        let path = workspace.resolve(file, PROJECT_EXTENSION)?;
        if let Some(project) = self.projects.get(&path) {
            return Ok(Arc::clone(project));
        }
        let text = workspace.read_text(&path, self.left)?;
        self.left -= text.len() as u64;
        let project = from_text(&text).map_err(|error| error.within(path.display()))?;
        let project = Arc::new(project);
        self.projects.insert(path, Arc::clone(&project));
        Ok(project)
    }
}
