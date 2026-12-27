//! `NAME.rig.json`: how the parts in `.vox` files fit together.
//!
//! It loads in Dungeon and Friends' `characters/manifest.rs` as it is, which reads `name` and
//! each part's `name`, `model`, `joint`, `attach` and `parent`, and the turns in `clips`. `mount`, `points`, `turns` and
//! `poses` are there for Backup. The README describes the format for whoever writes a reader.

use serde_json::{Map, Value, json};

use super::VoxModel;
use super::clips::clips;
use super::points::{by_name, numbers, points_in, position_in, turns};
use crate::document::{Part, Pose, Project};
use crate::files::json_text;

/// One part that was written.
pub struct Written<'a> {
    pub part: &'a Part,
    /// The file it is in, with `#N` when that holds several.
    pub reference: String,
    pub model: VoxModel,
}

/// Parts whose parent is not among the written ones come without one: they are then on their
/// own, and `mount` says where they go.
pub fn to_rig(name: &str, project: &Project, written: &[Written]) -> String {
    let parts: Vec<Value> = written
        .iter()
        .map(|one| entry(project, one, written))
        .collect();
    let mut rig = json!({"name": name, "parts": parts});
    let poses = poses(project, written);
    if !poses.is_empty() {
        rig["poses"] = Value::Object(poses);
    }
    let there = |part: &str| written.iter().any(|one| one.part.name == part);
    let clips = clips(project, there);
    if !clips.is_empty() {
        rig["clips"] = Value::Object(clips);
    }
    json_text(&rig)
}

fn entry(project: &Project, one: &Written, written: &[Written]) -> Value {
    let part = one.part;
    let joint = project.joint(part);
    let parent = part.on.as_ref().and_then(|seat| {
        let mut others = written.iter();
        others.find(|other| other.part.name == seat.part)
    });
    // Where the joint is on the parent. Without one: where it is in the project, so that a
    // model stands in the game where it was made.
    let attach = parent.map_or(joint, |parent| position_in(&parent.model, joint));
    let mut entry = json!({
        "name": part.name,
        "model": one.reference,
        "joint": numbers(position_in(&one.model, joint)),
        "attach": numbers(attach),
    });
    if let Some(parent) = parent {
        entry["parent"] = json!(parent.part.name);
    }
    let seat = part.on.as_ref().map(|seat| &seat.point);
    let point = seat.or_else(|| part.mount.as_ref().map(|mount| &mount.point));
    if let Some((point, (position, turn))) = point.zip(project.anchor(part)) {
        let position = numbers(position_in(&one.model, position));
        entry["mount"] = json!({"point": point, "position": position});
        if turn != 0 {
            entry["mount"]["turn"] = json!(turn);
        }
    }
    if !part.points.is_empty() {
        entry["points"] = Value::Object(by_name(&points_in(&one.model, &part.points)));
    }
    let turns = turns(&part.points);
    if !turns.is_empty() {
        entry["turns"] = Value::Object(turns);
    }
    entry
}

/// The poses, with only the parts that were written.
fn poses(project: &Project, written: &[Written]) -> Map<String, Value> {
    let there = |name: &String| written.iter().any(|one| one.part.name == *name);
    let stands = |pose: &Pose| -> Map<String, Value> {
        let kept = pose.iter().filter(|(part, _)| there(part));
        kept.map(|(part, stand)| {
            let stand = json!({"turn": numbers(stand.turn), "move": numbers(stand.shift)});
            (part.clone(), stand)
        })
        .collect()
    };
    let poses = project.poses.iter();
    poses
        .map(|(name, pose)| (name.clone(), stands(pose)))
        .filter(|(_, stands)| !stands.is_empty())
        .map(|(name, stands)| (name, Value::Object(stands)))
        .collect()
}
