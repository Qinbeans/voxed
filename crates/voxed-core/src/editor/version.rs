//! A project together with its voxels and mesh, which are worked out from it.

use std::cell::OnceCell;

use crate::document::Project;
use crate::error::Result;
use crate::mesh::{Mesh, mesh};
use crate::voxels::{Built, build};

pub struct Version {
    pub project: Project,
    pub built: Built,
    /// Made when first asked for.
    mesh: OnceCell<Result<Mesh>>,
}

impl Version {
    pub fn of(project: Project) -> Result<Self> {
        project.check()?;
        Ok(Self {
            built: build(&project)?,
            mesh: OnceCell::new(),
            project,
        })
    }

    pub fn mesh(&self) -> Result<&Mesh> {
        let made = self.mesh.get_or_init(|| mesh(&self.built.grid));
        made.as_ref().map_err(Clone::clone)
    }
}
