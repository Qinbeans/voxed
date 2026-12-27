//! A project together with its voxels and meshes, which are worked out from it.

use std::cell::OnceCell;

use crate::document::Project;
use crate::error::Result;
use crate::mesh::{Mesh, meshes};
use crate::voxels::{Built, build};

pub struct Version {
    pub project: Project,
    pub built: Built,
    /// Made when first asked for.
    meshes: OnceCell<Result<Vec<Mesh>>>,
}

impl Version {
    pub fn of(project: Project) -> Result<Self> {
        project.check()?;
        Ok(Self {
            built: build(&project)?,
            meshes: OnceCell::new(),
            project,
        })
    }

    /// One for each part, in the project's order.
    pub fn meshes(&self) -> Result<&[Mesh]> {
        let grids = || self.built.parts.iter().map(|part| &part.grid);
        let made = self.meshes.get_or_init(|| meshes(grids()));
        made.as_deref().map_err(Clone::clone)
    }
}
