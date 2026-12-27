//! Making parts move over time.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::document::{Clip, Marker, Project, Track};
use crate::error::Result;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SetClip {
    /// The clip's name, such as "reload". An existing one is replaced whole.
    pub name: String,
    /// How long it takes, in seconds: more than 0, at most 60.
    pub duration: f64,
    /// Whether it starts again at its end. Give such a clip the same first and last keys.
    #[serde(default, rename = "loop")]
    pub looping: bool,
    /// By part, its keys: how it stands at a time, such as {"magazine": [{"at": 0}, {"at": 0.4,
    /// "move": [0, 0, -80]}]}. Parts without keys do not move, but follow what they sit on.
    pub tracks: BTreeMap<String, Track>,
    /// Named moments for sounds and effects, such as {"name": "magazine_out", "at": 0.4}.
    #[serde(default)]
    pub markers: Vec<Marker>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RemoveClip {
    /// The clip to remove.
    pub name: String,
}

pub fn set(project: &mut Project, set: &SetClip) -> Result<()> {
    let mut clip = Clip {
        duration: set.duration,
        looping: set.looping,
        tracks: set.tracks.clone(),
        markers: set.markers.clone(),
    };
    for keys in clip.tracks.values_mut() {
        keys.sort_by(|a, b| a.at.total_cmp(&b.at));
    }
    clip.markers.sort_by(|a, b| a.at.total_cmp(&b.at));
    project.check_clip(&clip)?;
    project.clips.insert(set.name.clone(), clip);
    Ok(())
}

pub fn remove(project: &mut Project, remove: &RemoveClip) -> Result<()> {
    project.clip(&remove.name)?;
    project.clips.remove(&remove.name);
    Ok(())
}
