//! A whole project, as saved.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use super::{Palette, Part, check_name};
use crate::config::limits::{MAX_PAINTED_CELLS, MAX_SHAPES, MAX_WORK};
use crate::error::{Error, Result, list};
use crate::shapes::Shape;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Project {
    pub name: String,
    pub palette: Palette,
    pub parts: Vec<Part>,
}

impl Project {
    pub fn new(name: &str) -> Result<Self> {
        let project = Self {
            name: name.to_owned(),
            palette: Palette::starter(),
            parts: vec![Part::default()],
        };
        project.check()?;
        Ok(project)
    }

    pub fn shapes(&self) -> impl Iterator<Item = &Shape> {
        self.parts.iter().flat_map(|part| &part.shapes)
    }

    /// The shapes new ones are added to: the only part's, until parts can be edited.
    pub fn shapes_mut(&mut self) -> &mut Vec<Shape> {
        if self.parts.is_empty() {
            self.parts.push(Part::default());
        }
        &mut self.parts[0].shapes
    }

    pub fn shape(&self, id: &str) -> Result<&Shape> {
        self.shapes()
            .find(|shape| shape.id == id)
            .ok_or_else(|| self.no_shape(id))
    }

    pub fn shape_position(&self, id: &str) -> Result<usize> {
        self.shapes()
            .position(|shape| shape.id == id)
            .ok_or_else(|| self.no_shape(id))
    }

    fn no_shape(&self, id: &str) -> Error {
        let ids = self.shapes().map(|shape| shape.id.as_str());
        Error::not_found(format!("no shape called {id:?}; there are: {}", list(ids)))
    }

    /// Everything that must hold however the project came about: an edit, or a file
    /// somebody changed by hand.
    pub fn check(&self) -> Result<()> {
        check_name("project", &self.name)?;
        self.palette.check()?;
        if self.parts.len() != 1 {
            return Err(Error::invalid(format!(
                "a project must have exactly one part in this version of VoxEd, not {}",
                self.parts.len()
            )));
        }
        check_name("part", &self.parts[0].name)?;

        let count = self.shapes().count();
        if count > MAX_SHAPES {
            return Err(Error::too_large(format!(
                "a project holds at most {MAX_SHAPES} shapes, not {count}"
            )));
        }
        let mut ids = HashSet::new();
        let (mut painted, mut work) = (0, 0);
        for shape in self.shapes() {
            check_name("shape", &shape.id)?;
            if !ids.insert(shape.id.as_str()) {
                return Err(Error::conflict(format!(
                    "two shapes are called {:?}; every id must be different",
                    shape.id
                )));
            }
            if let Some(color) = &shape.color {
                self.palette
                    .index(color)
                    .map_err(|error| error.within(format!("shape {:?}", shape.id)))?;
            }
            painted += shape.geometry.painted_cells();
            work += shape.work();
        }
        if painted > MAX_PAINTED_CELLS {
            return Err(Error::too_large(format!(
                "a project holds at most {MAX_PAINTED_CELLS} painted voxels, not {painted}; use \
                 boxes and other shapes for large areas"
            )));
        }
        if work > MAX_WORK {
            return Err(Error::too_large(format!(
                "the shapes cover {work} cells between them, overlaps and mirrored copies \
                 included; the most allowed is {MAX_WORK}. Make the largest shapes smaller"
            )));
        }
        Ok(())
    }
}
