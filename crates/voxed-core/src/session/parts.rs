//! The parts described: what sits on what, how large each is, and which are in each other's
//! way.

use std::collections::BTreeMap;

use serde::Serialize;
use serde_json::Value;

use super::looking::read_pose;
use crate::document::{Mount, Pose, Position, Seat};
use crate::editor::Version;
use crate::error::Result;
use crate::posing::{Overlap, Placed, overlaps, placements};
use crate::voxels::Bounds;

#[derive(Clone, Debug, Serialize)]
pub struct PartSummary {
    pub name: String,
    /// What it sits on. The one part without this carries all others.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub on: Option<Seat>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mount: Option<Mount>,
    /// What it turns about. In the pose, like the points and bounds.
    pub joint: Position,
    pub shapes: usize,
    pub voxels: usize,
    /// `None` for a part without voxels.
    pub bounds: Option<Bounds>,
    pub size: Option<[i32; 3]>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub points: Vec<PlaceSummary>,
}

#[derive(Clone, Debug, Serialize)]
pub struct PlaceSummary {
    pub name: String,
    pub position: Position,
    /// How what sits there is turned, in degrees around the y axis, without the pose.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub turn: Option<u16>,
    /// The parts that sit on it.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub holds: Vec<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct PartsSummary {
    /// Each after the one it sits on.
    pub parts: Vec<PartSummary>,
    /// Of all parts together, in the pose.
    pub bounds: Option<Bounds>,
    pub size: Option<[i32; 3]>,
    /// Parts that have voxels in the same cells.
    pub overlaps: Vec<Overlap>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub overlaps_note: Option<&'static str>,
    pub poses: BTreeMap<String, Pose>,
    pub clips: Vec<String>,
}

/// The parts at a glance.
#[derive(Clone, Debug, Serialize)]
pub struct PartsBrief {
    /// Each after the one it sits on.
    pub parts: Vec<PartBrief>,
    pub size: Option<[i32; 3]>,
    pub poses: Vec<String>,
    pub clips: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub overlaps_note: Option<&'static str>,
}

#[derive(Clone, Debug, Serialize)]
pub struct PartBrief {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub on: Option<Seat>,
    pub size: Option<[i32; 3]>,
    /// How many other parts it has voxels in the same cells with.
    pub overlaps: usize,
}

impl PartsSummary {
    pub fn brief(self) -> PartsBrief {
        let overlaps = |name: &String| {
            let found = self.overlaps.iter();
            found.filter(|pair| pair.parts.contains(name)).count()
        };
        PartsBrief {
            parts: self
                .parts
                .iter()
                .map(|part| PartBrief {
                    name: part.name.clone(),
                    on: part.on.clone(),
                    size: part.size,
                    overlaps: overlaps(&part.name),
                })
                .collect(),
            size: self.size,
            poses: self.poses.into_keys().collect(),
            clips: self.clips,
            overlaps_note: self.overlaps_note,
        }
    }
}

/// `moment` is a clip and a time in it, on top of the pose.
pub fn parts(
    version: &Version,
    pose: Option<&Value>,
    moment: Option<(&str, f64)>,
) -> Result<PartsSummary> {
    let project = &version.project;
    let mut pose = read_pose(project, pose)?;
    if let Some((name, at)) = moment {
        let clip = project.clip(name)?;
        clip.check_time(at)?;
        pose.extend(clip.pose(at));
    }
    let places = placements(project, &pose)?;
    let mut summaries = Vec::new();
    for number in project.branch(project.root()?) {
        let (part, place) = (&project.parts[number], places[number]);
        let grid = &version.built.parts[number].grid;
        // The voxels themselves, as a turned box around them would be too large.
        let corners = version.meshes()?[number]
            .quads
            .iter()
            .flat_map(|quad| quad.corners);
        let bounds = Bounds::around(corners.map(|corner| place.position(corner.map(f64::from))));
        let points = part.points.iter().map(|point| {
            let attached = project.attached(&part.name);
            let on =
                attached.filter(|part| part.on.as_ref().is_some_and(|s| s.point == point.name));
            PlaceSummary {
                name: point.name.clone(),
                position: place.position(point.position),
                turn: (point.turn != 0).then_some(point.turn),
                holds: on.map(|part| part.name.clone()).collect(),
            }
        });
        summaries.push(PartSummary {
            name: part.name.clone(),
            on: part.on.clone(),
            mount: part.mount.clone(),
            joint: place.position(project.joint(part)),
            shapes: part.shapes.len(),
            voxels: grid.count(),
            bounds,
            size: bounds.map(|bounds| bounds.size()),
            points: points.collect(),
        });
    }
    let placed = project.parts.iter().zip(&version.built.parts).zip(&places);
    let overlaps = overlaps(placed.map(|((part, built), placement)| Placed {
        name: &part.name,
        grid: &built.grid,
        placement: *placement,
    }));
    let bounds = summaries.iter().filter_map(|part| part.bounds);
    let bounds = bounds.reduce(Bounds::union);
    Ok(PartsSummary {
        parts: summaries,
        bounds,
        size: bounds.map(|bounds| bounds.size()),
        overlaps: overlaps.found,
        overlaps_note: (!overlaps.complete).then_some(
            "not every pair was compared: these parts are too large and too many in one place",
        ),
        poses: project.poses.clone(),
        clips: project.clips.keys().cloned().collect(),
    })
}
