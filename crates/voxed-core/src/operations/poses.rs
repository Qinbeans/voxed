//! Naming ways for the parts to stand.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::document::{Pose, Project};
use crate::error::{Error, Result};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SetPose {
    /// The pose's name, such as "folded". An existing one is replaced.
    pub name: String,
    /// The parts that stand differently from how they are modelled, such as
    /// {"stock": {"turn": [0, 0, 180]}}. Give turn, move or both. What sits on them follows.
    pub parts: Pose,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RemovePose {
    /// The pose to remove.
    pub name: String,
}

pub fn set(project: &mut Project, set: &SetPose) -> Result<()> {
    if set.parts.is_empty() {
        return Err(Error::invalid(
            "parts is empty: name at least one part, with its turn or move",
        ));
    }
    project.check_pose(&set.parts)?;
    project.poses.insert(set.name.clone(), set.parts.clone());
    Ok(())
}

pub fn remove(project: &mut Project, remove: &RemovePose) -> Result<()> {
    project.pose(&remove.name)?;
    project.poses.remove(&remove.name);
    Ok(())
}
