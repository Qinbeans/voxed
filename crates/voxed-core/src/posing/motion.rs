//! A pose or a clip worked out for a player, one step after the other.

use serde::{Deserialize, Serialize};

use super::placements;
use crate::config::POSES_PER_SECOND;
use crate::document::Project;
use crate::error::Result;
use crate::voxels::{Bounds, Built};

/// What a person chose to watch.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(tag = "kind", content = "name", rename_all = "snake_case")]
pub enum Watched {
    Pose(String),
    Clip(String),
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Motion {
    /// One for a pose. A clip has [`POSES_PER_SECOND`], as in the game, and one at its end
    /// unless it loops.
    pub frames: Vec<Frame>,
    /// Around all of it.
    pub bounds: Option<Bounds>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Frame {
    /// In seconds.
    pub at: f64,
    /// For each part, in the project's order: the three rows of its turn and move.
    pub parts: Vec<[f64; 12]>,
}

pub fn motion(project: &Project, built: &Built, watched: &Watched) -> Result<Motion> {
    let poses = match watched {
        Watched::Pose(name) => vec![(0.0, project.pose(name)?.clone())],
        Watched::Clip(name) => {
            let clip = project.clip(name)?;
            // Rounding must not add a step at the very end.
            let steps = (clip.duration * POSES_PER_SECOND - 1e-6).ceil() as usize;
            let mut times: Vec<f64> = (0..steps).map(|n| n as f64 / POSES_PER_SECOND).collect();
            if !clip.looping {
                times.push(clip.duration);
            }
            times.into_iter().map(|at| (at, clip.pose(at))).collect()
        }
    };
    let filled: Vec<Option<Bounds>> = built
        .parts
        .iter()
        .map(|part| part.grid.filled_bounds())
        .collect();
    let mut bounds: Option<Bounds> = None;
    let mut frames = Vec::new();
    for (at, pose) in poses {
        let places = placements(project, &pose)?;
        for (place, filled) in places.iter().zip(&filled) {
            if let Some(reach) = filled.as_ref().map(|filled| place.bounds(filled)) {
                bounds = Some(bounds.map_or(reach, |all| all.union(reach)));
            }
        }
        frames.push(Frame {
            at,
            parts: places.iter().map(super::Placement::rows).collect(),
        });
    }
    Ok(Motion { frames, bounds })
}
