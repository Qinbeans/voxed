//! Stands in for `dungeon_and_friends/rust/src/characters/rig.rs`, which needs the game's engine.
//! Only what `manifest.rs` builds is here, with the same names and fields.

use std::collections::BTreeMap;

use anyhow::Result;

use crate::voxel::edit::Point;
use crate::voxel::model::VoxelModel;

pub type Angles = [f64; 3];
pub type Clips = BTreeMap<String, Clip>;

pub struct Part {
    pub name: String,
    pub model: VoxelModel,
    pub joint: Point,
    pub attach: Point,
    pub parent: Option<String>,
}

pub struct Keyframe {
    pub time: f64,
    pub angles: Angles,
}

pub struct Track {
    pub part: String,
    pub keys: Vec<Keyframe>,
}

pub struct Clip {
    pub duration: f64,
    pub looping: bool,
    pub tracks: Vec<Track>,
}

impl Clip {
    pub fn from_tracks(_: &str, duration: f64, tracks: Vec<Track>) -> Self {
        Self {
            duration,
            looping: true,
            tracks,
        }
    }
}

pub fn swing(part: &str, _: usize, _: f64, _: f64) -> Track {
    Track {
        part: part.to_owned(),
        keys: Vec::new(),
    }
}

pub struct Rig {
    pub parts: Vec<Part>,
}

impl Rig {
    pub fn new(parts: Vec<Part>) -> Result<Self> {
        Ok(Self { parts })
    }

    /// Every voxel at rest with its colour, by part: each part's own cells moved by
    /// `attach - joint`, and by the same of all it sits on, as in the game.
    pub fn at_rest(&self) -> BTreeMap<String, Vec<([i32; 3], [u8; 4])>> {
        let parts = self.parts.iter().map(|part| {
            let mut offset = [0.0; 3];
            let mut above = Some(part);
            while let Some(link) = above {
                for axis in 0..3 {
                    offset[axis] += link.attach[axis] - link.joint[axis];
                }
                above = self
                    .parts
                    .iter()
                    .find(|other| Some(&other.name) == link.parent.as_ref());
            }
            assert!(offset.iter().all(|n| n.fract() == 0.0));
            let [dx, dy, dz] = offset.map(|n| n as i32);
            let cells = part
                .model
                .cells()
                .map(|((x, y, z), color)| ([x + dx, y + dy, z + dz], part.model.palette[&color]));
            (part.name.clone(), cells.collect())
        });
        parts.collect()
    }
}
