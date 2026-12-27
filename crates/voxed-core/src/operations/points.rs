//! Naming places on the model.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::moving::{carry, whole_step};
use crate::document::{Point, Position, Project};
use crate::error::{Error, Result, list};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SetPoint {
    /// What the game calls it, such as "grip" or "muzzle".
    pub name: String,
    /// [x, y, z], in whole numbers (between cells) or halves (the middle of a cell).
    pub position: Position,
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

/// Add a point, or move the one with that name.
pub fn set(project: &mut Project, set: &SetPoint) -> Result<()> {
    let part = project.part_or_root(set.part.as_deref())?;
    let point = Point {
        name: set.name.clone(),
        position: set.position,
    };
    point.check()?;
    let points = &mut project.parts[part].points;
    let Some(have) = points.iter_mut().find(|have| have.name == point.name) else {
        points.push(point);
        return Ok(());
    };
    let from = std::mem::replace(&mut have.position, point.position);
    let sitting = sitting(project, part, &set.name);
    if set.carry && !sitting.is_empty() {
        let step = whole_step(from, set.position)?;
        for part in sitting {
            carry(project, part, step)?;
        }
    }
    Ok(())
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
