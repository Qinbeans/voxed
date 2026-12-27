//! What to look at: which parts, and in which pose.

use std::collections::HashSet;

use serde_json::Value;

use crate::document::{Pose, Project};
use crate::editor::Version;
use crate::error::{Error, Result};
use crate::input;
use crate::posing::placements;
use crate::render::Scene;

/// Left out, everything is shown as it is modelled.
#[derive(Clone, Debug, Default)]
pub struct Look {
    /// See [`read_pose`].
    pub pose: Option<Value>,
    /// Only these parts.
    pub parts: Vec<String>,
    /// All parts but these and what sits on them.
    pub hide: Vec<String>,
}

/// A pose as asked for: its name, or its own `{part: {turn, move}}`.
pub fn read_pose(project: &Project, pose: Option<&Value>) -> Result<Pose> {
    match pose {
        None | Some(Value::Null) => Ok(Pose::new()),
        Some(Value::String(name)) => Ok(project.pose(name)?.clone()),
        Some(given @ Value::Object(_)) => {
            let pose = input::read(given.clone()).map_err(|error| error.within("pose"))?;
            project
                .check_pose(&pose)
                .map_err(|error| error.within("pose"))?;
            Ok(pose)
        }
        Some(_) => Err(Error::invalid(
            "pose must be the name of a pose, or one written out, such as \
             {\"stock\": {\"turn\": [0, 0, 180]}}",
        )),
    }
}

/// Which parts to show, as places in the project's list.
fn shown(project: &Project, look: &Look) -> Result<Vec<usize>> {
    if !look.parts.is_empty() && !look.hide.is_empty() {
        return Err(Error::invalid(
            "give parts or hide, but not both: parts shows only the ones named, hide all others",
        ));
    }
    if !look.parts.is_empty() {
        let parts = look.parts.iter().map(|name| project.part_index(name));
        return parts.collect();
    }
    let mut hidden = HashSet::new();
    for name in &look.hide {
        hidden.extend(project.branch(project.part_index(name)?));
    }
    let mut parts: Vec<usize> = (0..project.parts.len()).collect();
    parts.retain(|part| !hidden.contains(part));
    if parts.is_empty() {
        return Err(Error::invalid(
            "nothing is left to show: hide leaves out the parts named and all that sits on them. \
             Use parts to name the ones to show instead",
        ));
    }
    Ok(parts)
}

pub fn scene<'a>(version: &'a Version, look: &Look) -> Result<Scene<'a>> {
    let project = &version.project;
    let shown = shown(project, look)?;
    let places = placements(project, &read_pose(project, look.pose.as_ref())?)?;
    let meshes = version.meshes()?;
    let mut points = Vec::new();
    for part in &shown {
        let part = (&project.parts[*part], places[*part]);
        points.extend(part.0.points.iter().map(|point| {
            // The part's name only where the point's does not say enough.
            let same = project
                .points()
                .filter(|(_, other)| other.name == point.name);
            let name = match same.count() {
                1 => point.name.clone(),
                _ => format!("{}/{}", part.0.name, point.name),
            };
            (name, part.1.position(point.position))
        }));
    }
    Ok(Scene {
        palette: &project.palette,
        meshes: shown
            .iter()
            .map(|part| (&meshes[*part], places[*part]))
            .collect(),
        points,
    })
}
