//! Naming places on the model.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::document::{Point, Project};
use crate::error::{Error, Result, list};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RemovePoint {
    /// The point to remove.
    pub name: String,
}

/// Add a point, or move the one with that name.
pub fn set(project: &mut Project, point: &Point) -> Result<()> {
    point.check()?;
    let points = &mut project.points;
    match points.iter_mut().find(|have| have.name == point.name) {
        Some(have) => have.position = point.position,
        None => points.push(point.clone()),
    }
    Ok(())
}

pub fn remove(project: &mut Project, remove: &RemovePoint) -> Result<()> {
    let points = &mut project.points;
    let position = points.iter().position(|point| point.name == remove.name);
    let position = position.ok_or_else(|| {
        let names = points.iter().map(|point| &point.name);
        Error::not_found(format!(
            "no point called {:?}; there are: {}",
            remove.name,
            list(names)
        ))
    })?;
    points.remove(position);
    Ok(())
}
