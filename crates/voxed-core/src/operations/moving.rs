//! Moving a part together with everything on it.

use crate::document::{Part, Project};
use crate::error::{Error, Result};
use crate::posing::{turned, turned_track};
use crate::shapes::{Anchor, Placing};

/// From one place to another: shapes cannot stand between cells.
pub fn step(from: Anchor, to: Anchor) -> Result<Placing> {
    Placing::between(from, to).ok_or_else(|| {
        Error::invalid(format!(
            "from {:?} to {:?} is not a whole number of voxels, and what sits there can only \
             follow by whole ones: choose a place that is whole voxels away, or use carry: false \
             to leave the parts where they are",
            from.0, to.0
        ))
    })
}

/// Place a part's shapes, points, joint and mount. Returns the shapes that had to become
/// painted voxels.
pub fn place(part: &mut Part, placing: &Placing) -> Result<Vec<String>> {
    let mut painted = Vec::new();
    for shape in &mut part.shapes {
        if shape.place(placing)? {
            painted.push(shape.id.clone());
        }
    }
    for point in &mut part.points {
        point.position = placing.position(point.position);
        point.turn = (point.turn + u16::from(placing.quarters()) * 90) % 360;
    }
    part.joint = part.joint.map(|joint| placing.position(joint));
    if let Some(mount) = &mut part.mount {
        mount.position = placing.position(mount.position);
    }
    Ok(painted)
}

/// Place a part and all it carries, and turn their poses and clips with them.
pub fn carry(project: &mut Project, part: usize, placing: &Placing) -> Result<Vec<String>> {
    let mut painted = Vec::new();
    if placing.is_none() {
        return Ok(painted);
    }
    for number in project.branch(part) {
        painted.extend(place(&mut project.parts[number], placing)?);
        let name = &project.parts[number].name;
        for pose in project.poses.values_mut() {
            if let Some(stand) = pose.get_mut(name) {
                *stand = turned(stand, placing.quarters());
            }
        }
        for clip in project.clips.values_mut() {
            if let Some(keys) = clip.tracks.get_mut(name) {
                turned_track(keys, placing.quarters());
            }
        }
    }
    Ok(painted)
}
