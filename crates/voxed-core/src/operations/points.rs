//! Naming places on the model.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::moving::{carry, step};
use crate::document::{Point, Position, Project};
use crate::error::{Error, Result, list};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SetPoint {
    /// What the game calls it, such as "grip" or "muzzle".
    pub name: String,
    /// [x, y, z], in whole numbers (between cells) or halves (the middle of a cell).
    pub position: Position,
    /// How a part turns to sit here, in degrees around the y axis: 0, 90, 180 or 270. Seen from
    /// the front, 90 takes the part's top to the right, so 90 is for a rail on the right side
    /// and 270 for one on the left. Default: as it is, or 0 for a new point.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub turn: Option<u16>,
    /// The part it belongs to. Default: the one that sits on nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub part: Option<String>,
    /// When the point is already there and parts sit on it: true (default) moves them along,
    /// false leaves them where they are.
    #[serde(default = "yes")]
    pub carry: bool,
}

pub fn yes() -> bool {
    true
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RemovePoint {
    /// The point to remove.
    pub name: String,
    /// The part it belongs to. Default: the one that sits on nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub part: Option<String>,
}

/// Add a point, or move and turn the one with that name. Returns the shapes that had to become
/// painted voxels.
pub fn set(project: &mut Project, set: &SetPoint) -> Result<Vec<String>> {
    let part = project.part_or_root(set.part.as_deref())?;
    let have = project.parts[part].point(&set.name);
    let point = Point {
        name: set.name.clone(),
        position: set.position,
        turn: set.turn.or(have.map(|have| have.turn)).unwrap_or(0),
    };
    point.check()?;
    let points = &mut project.parts[part].points;
    let Some(have) = points.iter_mut().find(|have| have.name == point.name) else {
        points.push(point);
        return Ok(Vec::new());
    };
    let to = point.anchor();
    let from = std::mem::replace(have, point).anchor();
    let sitting = sitting(project, part, &set.name);
    let mut painted = Vec::new();
    if set.carry && !sitting.is_empty() {
        let step = step(from, to)?;
        for part in sitting {
            painted.extend(carry(project, part, &step)?);
        }
    }
    Ok(painted)
}

pub fn remove(project: &mut Project, remove: &RemovePoint) -> Result<()> {
    let part = project.part_or_root(remove.part.as_deref())?;
    let points = &project.parts[part].points;
    let place = points.iter().position(|point| point.name == remove.name);
    let place = place.ok_or_else(|| {
        let all = project
            .points()
            .map(|(part, point)| format!("{} (part {})", point.name, part.name));
        Error::not_found(format!(
            "part {:?} has no point called {:?}; there are: {}",
            project.parts[part].name,
            remove.name,
            list(all)
        ))
    })?;
    let sitting = sitting(project, part, &remove.name);
    if !sitting.is_empty() {
        let names = sitting.iter().map(|part| &project.parts[*part].name);
        return Err(Error::conflict(format!(
            "{} sits on the point {:?}: use edit_part to put it on another point, or remove_part",
            list(names),
            remove.name
        )));
    }
    project.parts[part].points.remove(place);
    Ok(())
}

/// The parts that sit on a point, as places in the list.
fn sitting(project: &Project, part: usize, point: &str) -> Vec<usize> {
    let name = &project.parts[part].name;
    let parts = project.parts.iter().enumerate();
    let on = parts.filter(|(_, part)| {
        let seat = part.on.as_ref();
        seat.is_some_and(|seat| seat.part == *name && seat.point == point)
    });
    on.map(|(number, _)| number).collect()
}
