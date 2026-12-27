//! Taking a part from another project: in place of one, or on an empty point.

use std::collections::{BTreeMap, HashSet};
use std::sync::Arc;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::moving::{carry, place};
use super::parts::{refuse_taken_part, remove_branch, seated};
use crate::config::limits::MAX_NAME;
use crate::document::{Clip, Mount, Part, Project, Seat};
use crate::error::{Error, Result};
use crate::posing::{turned, turned_track};
use crate::shapes::{Anchor, Placing};

/// The project a part comes from. An operation names only its file; whoever may read files
/// fills this in before the operation is carried out.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Loaded(pub Option<Arc<Project>>);

impl Loaded {
    pub fn get(&self, file: &str) -> Result<&Arc<Project>> {
        let project = self.0.as_ref();
        project.ok_or_else(|| Error::file(format!("{file} was not read")))
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ExchangePart {
    /// The part to replace. The new one takes over its name, its point and what sits on it.
    pub part: String,
    /// The project file with the new part, ending in .voxed.json. save_part writes such files.
    pub file: String,
    /// Which part of that file. Default: the one that sits on nothing there.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from_part: Option<String>,
    #[serde(skip)]
    #[schemars(skip)]
    pub loaded: Loaded,
}

/// What came with a part from another file, and what had to change for it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Arrival {
    pub part: String,
    pub shapes: usize,
    /// Parts that sat on the old one where the new one has no point for them, and what sat on
    /// those. They are gone from the project.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub left_off: Vec<String>,
    /// Shapes whose id was taken: old and new.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub renamed_shapes: BTreeMap<String, String>,
    /// Colours whose name stands for another colour here: old and new.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub renamed_colors: BTreeMap<String, String>,
    /// Poses that the file has for this part, which now hold here too.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub poses: Vec<String>,
    /// The same for clips.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub clips: Vec<String>,
    /// Shapes that cannot be turned exactly, and are painted voxels now.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub became_voxels: Vec<String>,
    /// Its shapes, by their ids here.
    #[serde(skip)]
    pub ids: Vec<String>,
}

/// Put a part from `source` where `name` is. It takes over the name, and what sat on the old
/// part goes to the points with the same names.
pub fn exchange(
    project: &mut Project,
    name: &str,
    source: &Project,
    from_part: Option<&str>,
) -> Result<Arrival> {
    let mut old = project.parts[project.part_index(name)?].clone();
    let new = chosen(source, from_part)?;
    let here = project.anchor(&old);
    let there = source.anchor(new);
    let placing = match (there, here) {
        (Some(there), Some(here)) => placing(new, there, here)?,
        // The part that carries all others has no place to go to, so it stays where it is.
        _ if old.on.is_none() => fixed(),
        _ => return Err(no_mount(new)),
    };

    let sitting: Vec<(String, String)> = project
        .attached(name)
        .filter_map(|part| Some((part.name.clone(), part.on.as_ref()?.point.clone())))
        .collect();
    let mut left_off = Vec::new();
    for (part, point) in &sitting {
        if new.point(point).is_none() {
            left_off.extend(remove_branch(project, project.part_index(part)?));
        }
    }

    let number = project.part_index(name)?;
    // Out of the way, so that its ids and points are free.
    project.parts[number].shapes.clear();
    let (mut part, mut arrival) = bring(project, source, new, name, &placing)?;
    part.on = old.on.take();
    part.mount = match part.on {
        Some(_) => None,
        None => old.mount.take().or(part.mount),
    };
    project.parts[number] = part;
    for (part, point) in &sitting {
        let points = (old.point(point), project.parts[number].point(point));
        let (Some(from), Some(to)) = points else {
            continue;
        };
        let step = Placing::between(from.anchor(), to.anchor()).ok_or_else(|| {
            Error::invalid(format!(
                "part {part:?} would end up between voxels: the point {point:?} is {:?} here and \
                 {:?} on the new part, which is not whole voxels away. Correct the point in the \
                 other file, or remove {part:?} first",
                from.position, to.position
            ))
        })?;
        let painted = carry(project, project.part_index(part)?, &step)?;
        arrival.became_voxels.extend(painted);
    }
    arrival.left_off = left_off;
    Ok(arrival)
}

/// Put a part from `source` on a point, as a new one.
pub fn add(
    project: &mut Project,
    name: &str,
    seat: &Seat,
    source: &Project,
    from_part: Option<&str>,
) -> Result<Arrival> {
    refuse_taken_part(project, name)?;
    // On the point first: that says what is wrong with a point that is not there.
    project.parts.push(Part {
        on: Some(seat.clone()),
        ..Part::new(name)
    });
    let number = project.parts.len() - 1;
    seated(project, number)?;
    let new = chosen(source, from_part)?;
    let there = source.anchor(new).ok_or_else(|| no_mount(new))?;
    let here = project.anchor(&project.parts[number]);
    let placing = placing(new, there, here.unwrap_or_default())?;
    let (mut part, arrival) = bring(project, source, new, name, &placing)?;
    part.on = Some(seat.clone());
    part.mount = None;
    project.parts[number] = part;
    Ok(arrival)
}

fn chosen<'a>(source: &'a Project, from_part: Option<&str>) -> Result<&'a Part> {
    let number = source.part_or_root(from_part);
    let number = number.map_err(|error| error.within(format!("project {:?}", source.name)))?;
    Ok(&source.parts[number])
}

fn no_mount(new: &Part) -> Error {
    Error::invalid(format!(
        "part {:?} in the other file does not say where it goes: open that file and give the part \
         a mount with edit_part, such as {{\"point\": \"barrel\", \"position\": [0, 114, 52]}}, or \
         write part files with save_part, which does it",
        new.name
    ))
}

fn fixed() -> Placing {
    Placing::between(Anchor::default(), Anchor::default()).expect("no step is a whole step")
}

fn placing(new: &Part, there: Anchor, here: Anchor) -> Result<Placing> {
    Placing::between(there, here).ok_or_else(|| {
        Error::invalid(format!(
            "part {:?} would end up between voxels: its mount is at {:?} and goes to {:?}, turned \
             by {} degrees. Move the mount in the other file, or the point here, by half a voxel",
            new.name, there.0, here.0, here.1
        ))
    })
}

/// A copy of a part with places, ids and colours as they have to be here. Its colours, poses
/// and clips are added to the project.
fn bring(
    project: &mut Project,
    source: &Project,
    new: &Part,
    name: &str,
    placing: &Placing,
) -> Result<(Part, Arrival)> {
    let mut part = new.clone();
    name.clone_into(&mut part.name);
    let renamed_shapes = rename_shapes(project, &mut part);
    let renamed_colors = share_colors(project, source, &mut part)?;
    let became_voxels = place(&mut part, placing)?;
    let mut poses = Vec::new();
    for (pose, stands) in &source.poses {
        if let Some(stand) = stands.get(&new.name) {
            let stands = project.poses.entry(pose.clone()).or_default();
            stands.insert(name.to_owned(), turned(stand, placing.quarters()));
            poses.push(pose.clone());
        }
    }
    let arrival = Arrival {
        part: name.to_owned(),
        shapes: part.shapes.len(),
        left_off: Vec::new(),
        renamed_shapes,
        renamed_colors,
        poses,
        clips: bring_clips(project, source, &new.name, name, placing.quarters()),
        became_voxels,
        ids: part.shapes.iter().map(|shape| shape.id.clone()).collect(),
    };
    Ok((part, arrival))
}

/// Add how a part moves in the source's clips. Where there is a clip with that name, it is made
/// to last as long as that one.
fn bring_clips(
    project: &mut Project,
    source: &Project,
    from: &str,
    name: &str,
    quarters: u8,
) -> Vec<String> {
    let mut brought = Vec::new();
    for (clip_name, theirs) in &source.clips {
        let Some(keys) = theirs.tracks.get(from) else {
            continue;
        };
        let mut keys = keys.clone();
        turned_track(&mut keys, quarters);
        let ours = project
            .clips
            .entry(clip_name.clone())
            .or_insert_with(|| Clip {
                tracks: BTreeMap::new(),
                ..theirs.clone()
            });
        if ours.duration != theirs.duration {
            for key in &mut keys {
                key.at = (key.at / theirs.duration * ours.duration).min(ours.duration);
            }
        }
        ours.tracks.insert(name.to_owned(), keys);
        brought.push(clip_name.clone());
    }
    brought
}

fn rename_shapes(project: &Project, part: &mut Part) -> BTreeMap<String, String> {
    let taken: HashSet<&str> = project.shapes().map(|shape| shape.id.as_str()).collect();
    let mut own: HashSet<String> = part.shapes.iter().map(|shape| shape.id.clone()).collect();
    let mut renamed = BTreeMap::new();
    for shape in &mut part.shapes {
        if taken.contains(shape.id.as_str()) {
            let id = free_name(&shape.id, |id| taken.contains(id) || own.contains(id));
            own.insert(id.clone());
            renamed.insert(std::mem::replace(&mut shape.id, id.clone()), id);
        }
    }
    renamed
}

/// Add the colours that the part uses. One that is here already, by name and value, is shared.
fn share_colors(
    project: &mut Project,
    source: &Project,
    part: &mut Part,
) -> Result<BTreeMap<String, String>> {
    let used: HashSet<String> = part
        .shapes
        .iter()
        .flat_map(|shape| shape.colors().map(str::to_owned))
        .collect();
    let theirs = source.palette.colors.iter();
    let mut names = BTreeMap::new();
    for color in theirs.filter(|color| used.contains(&color.name)) {
        let ours = &mut project.palette.colors;
        // Free, or already this colour: a second part from the same file shares the first's.
        let name = free_name_or_same(&color.name, |name| {
            let have = ours.iter().find(|have| have.name == name);
            have.is_some_and(|have| have.color != color.color)
        });
        if !ours.iter().any(|have| have.name == name) {
            let mut color = color.clone();
            color.name.clone_from(&name);
            ours.push(color);
        }
        if name != color.name {
            names.insert(color.name.clone(), name);
        }
    }
    for color in part.shapes.iter_mut().flat_map(|shape| shape.colors_mut()) {
        if let Some(name) = names.get(color) {
            color.clone_from(name);
        }
    }
    let check = project.palette.check();
    check.map_err(|error| error.within("with the part's colours"))?;
    Ok(names)
}

fn free_name_or_same(name: &str, taken: impl Fn(&str) -> bool) -> String {
    match taken(name) {
        true => free_name(name, taken),
        false => name.to_owned(),
    }
}

/// A part as a project of its own, which can be exchanged into others. It stands as it would
/// without the turn of its point. With it, the shapes that had to become painted voxels.
pub fn take_out(
    project: &Project,
    name: &str,
    with_attached: bool,
) -> Result<(Project, Vec<String>)> {
    let number = project.part_index(name)?;
    let mut numbers = project.branch(number);
    if !with_attached {
        numbers.truncate(1);
    }
    let mut parts: Vec<Part> = numbers.iter().map(|n| project.parts[*n].clone()).collect();
    let used: HashSet<String> = parts
        .iter()
        .flat_map(|part| &part.shapes)
        .flat_map(|shape| shape.colors().map(str::to_owned))
        .collect();
    let mut palette = project.palette.clone();
    if !used.is_empty() {
        palette.colors.retain(|color| used.contains(&color.name));
    }

    let mut placing = fixed();
    if let Some((seat, (_, point))) = parts[0].on.take().zip(project.seat(&project.parts[number])) {
        parts[0].mount = Some(Mount {
            point: seat.point,
            position: point.position,
        });
        placing = Placing::upright(point.anchor());
    }
    let mut own = Project {
        name: name.to_owned(),
        palette,
        parts,
        poses: project.poses.clone(),
        clips: project.clips.clone(),
    };
    let kept: HashSet<String> = own.parts.iter().map(|part| part.name.clone()).collect();
    own.retain_motion(|part| kept.contains(part));
    let painted = carry(&mut own, 0, &placing)?;
    own.check()?;
    Ok((own, painted))
}

/// `lid-2`, `lid-3` and so on: the first that is free.
pub fn free_name(name: &str, taken: impl Fn(&str) -> bool) -> String {
    // Room for the number in the longest name.
    let start: String = name.chars().take(MAX_NAME - 6).collect();
    let start = start.trim_end();
    (2..)
        .map(|number| format!("{start}-{number}"))
        .find(|name| !taken(name))
        .unwrap_or_default()
}
