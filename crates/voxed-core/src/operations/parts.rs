//! Dividing a model into parts, and saying what sits on what.

use schemars::JsonSchema;
use serde::{Deserialize, Deserializer, Serialize};

use super::exchanging::{self, Arrival, Loaded};
use super::moving::{carry, step};
use super::points::yes;
use super::shapes::refuse_taken;
use crate::document::{Mount, Part, Position, Project, Seat};
use crate::error::{Error, Result, list};
use crate::shapes::{Axis, Shape};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AddPart {
    /// The new part's name, such as "stock".
    pub name: String,
    /// What it sits on: a part, and the name of a point on it, made with set_point first.
    pub on: Seat,
    /// What it turns about in a pose, as [x, y, z]. Default: the point it sits on, or what the
    /// part in the file has.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub joint: Option<Position>,
    /// Take the part from this project file, ending in .voxed.json, with all its shapes. Its
    /// mount goes onto the point. Default: an empty part.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    /// With file: which part of it. Default: the one that sits on nothing there.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from_part: Option<String>,
    #[serde(skip)]
    #[schemars(skip)]
    pub loaded: Loaded,
}

/// Only the fields given change.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EditPart {
    /// The part to change.
    pub name: String,
    /// Rename it. What sits on it, the poses and the clips follow.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub new_name: Option<String>,
    /// Put it on another point. It moves there with all that sits on it, unless carry is false.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on: Option<Seat>,
    /// What it turns about in a pose, as [x, y, z]. null: the point it sits on.
    #[serde(
        default,
        deserialize_with = "given",
        skip_serializing_if = "Option::is_none"
    )]
    #[schemars(with = "Option<Position>")]
    pub joint: Option<Option<Position>>,
    /// Only for the part that sits on nothing, in a file made for one part: the point it goes
    /// on in the whole model, and where that is here. null takes it away.
    #[serde(
        default,
        deserialize_with = "given",
        skip_serializing_if = "Option::is_none"
    )]
    #[schemars(with = "Option<Mount>")]
    pub mount: Option<Option<Mount>>,
    /// With on: false changes what it sits on and leaves it where it is.
    #[serde(default = "yes")]
    pub carry: bool,
}

/// Tells `null` from a field that is left out.
fn given<'de, T: Deserialize<'de>, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<T>, D::Error> {
    T::deserialize(deserializer).map(Some)
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RemovePart {
    /// The part to remove, with its shapes.
    pub name: String,
    /// Also remove every part that sits on it. Without this, one that carries others stays.
    #[serde(default)]
    pub with_attached: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MoveShapes {
    /// Ids of shapes, in any part. * stands for any text: "mag*" is every id that begins with
    /// mag.
    pub ids: Vec<String>,
    /// Ids to leave where they are, although ids names them. * works here too.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub except: Vec<String>,
    /// The part to put them in. They keep their places and their order, on top of the shapes
    /// that are there.
    pub to: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SplitShape {
    /// The shape to cut in two. The piece with the lower coordinates keeps this id.
    pub id: String,
    /// The axis to cut across.
    pub axis: Axis,
    /// Where on that axis, between cells: 90 cuts between cells 89 and 90.
    pub at: i32,
    /// The id of the other piece, which comes right after the first one.
    pub new_id: String,
}

/// Says what came with a part from a file.
pub fn add(project: &mut Project, add: &AddPart) -> Result<Option<Arrival>> {
    if let Some(file) = &add.file {
        let (source, from_part) = (add.loaded.get(file)?, add.from_part.as_deref());
        let arrival = exchanging::add(project, &add.name, &add.on, source, from_part)?;
        if let (Some(joint), Some(part)) = (add.joint, project.parts.last_mut()) {
            part.joint = Some(joint);
        }
        return Ok(Some(arrival));
    }
    if add.from_part.is_some() {
        return Err(Error::invalid(
            "from_part is a part in another file: give that file too",
        ));
    }
    refuse_taken_part(project, &add.name)?;
    project.parts.push(Part {
        on: Some(add.on.clone()),
        joint: add.joint,
        ..Part::new(&add.name)
    });
    // Now rather than at the end of a batch, so that the error names the right operation.
    seated(project, project.parts.len() - 1)?;
    Ok(None)
}

/// Returns the shapes that had to become painted voxels.
pub fn edit(project: &mut Project, edit: &EditPart) -> Result<Vec<String>> {
    let number = project.part_index(&edit.name)?;
    let nothing = edit.new_name.is_none()
        && edit.on.is_none()
        && edit.joint.is_none()
        && edit.mount.is_none();
    if nothing {
        return Err(Error::invalid(format!(
            "nothing to change on part {:?}: give new_name, on, joint or mount",
            edit.name
        )));
    }
    let mut painted = Vec::new();
    if let Some(seat) = &edit.on {
        painted = reseat(project, number, seat, edit.carry)?;
    }
    if let Some(joint) = edit.joint {
        project.parts[number].joint = joint;
    }
    if let Some(mount) = &edit.mount {
        project.parts[number].mount.clone_from(mount);
    }
    if let Some(new_name) = edit.new_name.as_ref().filter(|name| **name != edit.name) {
        rename(project, number, new_name)?;
    }
    Ok(painted)
}

fn reseat(project: &mut Project, number: usize, seat: &Seat, move_it: bool) -> Result<Vec<String>> {
    let part = &project.parts[number];
    let Some(from) = project.seat(part).map(|(_, point)| point.anchor()) else {
        return Err(Error::invalid(format!(
            "part {:?} is the one everything else sits on, so it cannot sit on something itself",
            part.name
        )));
    };
    let branch = project.branch(number);
    if branch
        .iter()
        .any(|held| project.parts[*held].name == seat.part)
    {
        return Err(Error::invalid(format!(
            "part {:?} cannot sit on {:?}, which is itself or sits on it",
            part.name, seat.part
        )));
    }
    project.parts[number].on = Some(seat.clone());
    seated(project, number)?;
    match project.anchor(&project.parts[number]) {
        Some(to) if move_it => carry(project, number, &step(from, to)?),
        _ => Ok(Vec::new()),
    }
}

fn rename(project: &mut Project, number: usize, new_name: &str) -> Result<()> {
    refuse_taken_part(project, new_name)?;
    let old = std::mem::replace(&mut project.parts[number].name, new_name.to_owned());
    let seats = project.parts.iter_mut().filter_map(|part| part.on.as_mut());
    for seat in seats.filter(|seat| seat.part == old) {
        new_name.clone_into(&mut seat.part);
    }
    for pose in project.poses.values_mut() {
        if let Some(stand) = pose.remove(&old) {
            pose.insert(new_name.to_owned(), stand);
        }
    }
    for clip in project.clips.values_mut() {
        if let Some(keys) = clip.tracks.remove(&old) {
            clip.tracks.insert(new_name.to_owned(), keys);
        }
    }
    Ok(())
}

pub fn remove(project: &mut Project, remove: &RemovePart) -> Result<()> {
    let number = project.part_index(&remove.name)?;
    if project.parts[number].on.is_none() {
        return Err(Error::invalid(format!(
            "part {:?} is the one everything else sits on, so it stays; remove its shapes instead",
            remove.name
        )));
    }
    let branch = project.branch(number);
    if branch.len() > 1 && !remove.with_attached {
        let attached = project.attached(&remove.name).map(|part| &part.name);
        return Err(Error::conflict(format!(
            "{} sits on part {:?}: use edit_part to put it elsewhere first, or with_attached: \
             true to remove everything on it too",
            list(attached),
            remove.name
        )));
    }
    remove_branch(project, number);
    Ok(())
}

/// Remove a part and all it carries, also from the poses and clips. Returns their names.
pub fn remove_branch(project: &mut Project, number: usize) -> Vec<String> {
    let branch = project.branch(number);
    let gone: Vec<String> = branch
        .iter()
        .map(|part| project.parts[*part].name.clone())
        .collect();
    project.parts.retain(|part| !gone.contains(&part.name));
    project.retain_motion(|part| !gone.iter().any(|name| name == part));
    gone
}

/// Returns the ids of the shapes that moved.
pub fn move_shapes(project: &mut Project, change: &MoveShapes) -> Result<Vec<String>> {
    let to = project.part_index(&change.to)?;
    if change.ids.is_empty() {
        return Err(Error::invalid("ids is empty: give at least one shape"));
    }
    for id in change.ids.iter().chain(&change.except) {
        if !project.shapes().any(|shape| matches(id, &shape.id)) {
            // Lists the ids there are.
            return Err(project.locate(id).err().unwrap_or_else(|| unmatched(id)));
        }
    }
    let wanted = |shape: &Shape| {
        let named = |ids: &[String]| ids.iter().any(|id| matches(id, &shape.id));
        named(&change.ids) && !named(&change.except)
    };
    let mut moved = Vec::new();
    for part in 0..project.parts.len() {
        if part == to {
            continue;
        }
        let shapes = std::mem::take(&mut project.parts[part].shapes);
        let (taken, left): (Vec<Shape>, Vec<Shape>) = shapes.into_iter().partition(&wanted);
        project.parts[part].shapes = left;
        moved.extend(taken);
    }
    if moved.is_empty() {
        return Err(Error::conflict(format!(
            "there is nothing to move: every shape that ids names is in part {:?} already, or \
             in except",
            change.to
        )));
    }
    let ids = moved.iter().map(|shape| shape.id.clone()).collect();
    project.parts[to].shapes.extend(moved);
    Ok(ids)
}

fn unmatched(id: &str) -> Error {
    Error::not_found(format!("no shape matches {id:?}"))
}

/// Whether an id fits a pattern, in which `*` is any text.
fn matches(pattern: &str, id: &str) -> bool {
    let Some((start, rest)) = pattern.split_once('*') else {
        return pattern == id;
    };
    let Some(mut left) = id.strip_prefix(start) else {
        return false;
    };
    let mut pieces: Vec<&str> = rest.split('*').collect();
    let end = pieces.pop().unwrap_or_default();
    for piece in pieces {
        // The first place it fits leaves the most for the others.
        let Some(at) = left.find(piece) else {
            return false;
        };
        left = &left[at + piece.len()..];
    }
    left.ends_with(end)
}

pub fn split(project: &mut Project, split: &SplitShape) -> Result<Vec<String>> {
    let (part, place) = project.locate(&split.id)?;
    refuse_taken(project, &split.new_id)?;
    let shapes = &mut project.parts[part].shapes;
    let (below, mut above) = shapes[place]
        .split(split.axis, split.at)
        .map_err(|error| error.within(format!("shape {:?}", split.id)))?;
    above.id.clone_from(&split.new_id);
    shapes[place] = below;
    shapes.insert(place + 1, above);
    Ok(vec![split.id.clone(), split.new_id.clone()])
}

pub fn refuse_taken_part(project: &Project, name: &str) -> Result<()> {
    if project.parts.iter().any(|part| part.name == name) {
        return Err(Error::conflict(format!(
            "there is already a part called {name:?}: use another name, or edit_part to change it"
        )));
    }
    Ok(())
}

pub fn seated(project: &Project, number: usize) -> Result<()> {
    let part = &project.parts[number];
    project
        .check_seat(part)
        .map_err(|error| error.within(format!("part {:?}", part.name)))
}
