//! Load a character -- geometry, joints and animations -- from files on disk.
//!
//! A `.vox` carries voxels and colours and says nothing about joints, so a rig has
//! a JSON manifest beside it saying how the pieces hinge:
//!
//! ```json
//! {
//!   "name": "villager",
//!   "parts": [
//!     {"name": "torso", "model": "villager.vox#0", "joint": [2, 1, 0]},
//!     {"name": "head",  "model": "villager.vox#1", "joint": [2, 2, 0],
//!      "attach": [2, 1, 6], "parent": "torso"}
//!   ],
//!   "clips": {
//!     "walk": {
//!       "duration": 1.0,
//!       "tracks": [
//!         {"part": "leg_left", "swing": {"axis": "x", "degrees": 26}},
//!         {"part": "head", "keys": [[0.0, [0, 0, 0]], [1.0, [0, 5, 0]]]}
//!       ]
//!     }
//!   }
//! }
//! ```
//!
//! `model` is relative to the manifest, with `#N` to pick one model out of several.
//! Explicit key times are in seconds.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde_json::{Map, Value, json};

use crate::characters::rig::{Clip, Clips, Keyframe, Part, Rig, Track, swing};
use crate::utils::text::{self, quoted};
use crate::voxel::edit::Point;
use crate::voxel::model::{VoxelModel, write_bytes};

const AXES: [&str; 3] = ["x", "y", "z"];

/// Build a rig from the manifest at a path.
pub fn load_rig(path: &Path) -> Result<Rig> {
    let data = read(path)?;
    in_file(path, rig_of(&data, path))
}

/// Build every clip in the manifest at a path.
pub fn load_clips(path: &Path) -> Result<Clips> {
    let data = read(path)?;
    in_file(path, clips_of(&data))
}

/// Say which file an error came from.
fn in_file<T>(path: &Path, result: Result<T>) -> Result<T> {
    result.map_err(|error| anyhow::anyhow!("{}: {error:#}", path.display()))
}

fn read(path: &Path) -> Result<Map<String, Value>> {
    let shown = path.display();
    if !path.is_file() {
        bail!("no such rig manifest: {shown}");
    }
    let text = std::fs::read_to_string(path).with_context(|| format!("cannot read {shown}"))?;
    match serde_json::from_str(&text) {
        Ok(Value::Object(data)) => Ok(data),
        Ok(_) => bail!("{shown}: a manifest must be a JSON object"),
        Err(error) => bail!("{shown} is not valid JSON: {error}"),
    }
}

fn rig_of(data: &Map<String, Value>, manifest: &Path) -> Result<Rig> {
    let entries = array(data, "parts")?;
    if entries.is_empty() {
        bail!("'parts' is empty, so there is no rig to build");
    }
    let mut files = HashMap::new();
    let mut parts = Vec::new();
    for entry in entries {
        let Value::Object(entry) = entry else {
            bail!("every entry in 'parts' must be an object");
        };
        let name = string(entry, "name")?;
        let reference = string(entry, "model")?;
        let parent = match entry.get("parent") {
            None | Some(Value::Null) => None,
            Some(Value::String(parent)) => Some(parent.clone()),
            Some(_) => bail!("part {} has a non-string 'parent'", quoted(name)),
        };
        let point = |key: &str| match entry.get(key) {
            Some(value) => vector(value, &format!("part {} '{key}'", quoted(name))),
            None => Ok([0.0; 3]),
        };
        parts.push(Part {
            name: name.to_owned(),
            model: model(reference, manifest, &mut files)?,
            joint: point("joint")?,
            attach: point("attach")?,
            parent,
        });
    }
    Rig::new(parts)
}

/// Resolve a `file.vox` or `file.vox#N` reference, relative to the manifest.
fn model(
    reference: &str,
    manifest: &Path,
    files: &mut HashMap<PathBuf, Vec<VoxelModel>>,
) -> Result<VoxelModel> {
    let (file, suffix) = match reference.split_once('#') {
        Some((file, suffix)) => (file, Some(suffix).filter(|suffix| !suffix.is_empty())),
        None => (reference, None),
    };
    let folder = manifest.parent().unwrap_or(Path::new(""));
    let path = folder.join(file);
    if !files.contains_key(&path) {
        if !path.is_file() {
            let folder = path.parent().unwrap_or(folder).display();
            bail!("no such model file {} (looked in {folder})", quoted(file));
        }
        files.insert(path.clone(), VoxelModel::read_all(&path)?);
    }
    let models = &files[&path];
    if models.is_empty() {
        bail!("{} contains no models", quoted(file));
    }
    let index = match suffix.map(str::parse::<usize>) {
        None => 0,
        Some(Ok(index)) => index,
        Some(Err(_)) => bail!("{} has a non-numeric model index", quoted(reference)),
    };
    models.get(index).cloned().with_context(|| {
        format!(
            "{} asks for model {index}, but {} holds {}",
            quoted(reference),
            quoted(file),
            models.len()
        )
    })
}

fn clips_of(data: &Map<String, Value>) -> Result<Clips> {
    match data.get("clips") {
        None => Ok(Clips::new()),
        Some(Value::Object(clips)) => clips
            .iter()
            .map(|(name, body)| Ok((name.clone(), clip(name, body)?)))
            .collect(),
        Some(_) => bail!("'clips' must be an object mapping name to clip"),
    }
}

fn clip(name: &str, body: &Value) -> Result<Clip> {
    let shown = quoted(name);
    let Value::Object(body) = body else {
        bail!("clip {shown} must be an object");
    };
    let duration = body.get("duration").map_or(Some(1.0), Value::as_f64);
    let Some(duration) = duration.filter(|seconds| *seconds > 0.0) else {
        bail!("clip {shown} needs a positive 'duration'");
    };
    // A swing is written in unit time and scaled to the clip; explicit keys are
    // already in seconds.
    let (mut swings, mut explicit) = (Vec::new(), Vec::new());
    for entry in array(body, "tracks")? {
        let Value::Object(entry) = entry else {
            bail!("clip {shown}: every track must be an object");
        };
        let part = string(entry, "part")?;
        let within = format!("clip {shown}, part {}", quoted(part));
        match entry.get("swing") {
            Some(spec) => swings.push(swing_of(part, spec, &within)?),
            None => explicit.push(track(part, array(entry, "keys")?, &within)?),
        }
    }
    let mut made = Clip::from_tracks(name, duration, swings);
    made.tracks.extend(explicit);
    made.looping = body
        .get("loop")
        .is_none_or(|value| value.as_bool().unwrap_or(true));
    Ok(made)
}

fn swing_of(part: &str, spec: &Value, within: &str) -> Result<Track> {
    let Value::Object(spec) = spec else {
        bail!("{within}: 'swing' is not an object");
    };
    let axis = spec.get("axis").cloned().unwrap_or(json!("x"));
    let Some(index) = AXES.iter().position(|have| axis == **have) else {
        let axis = text::value(&axis);
        bail!("{within}: axis {axis} is not one of {}", text::list(AXES));
    };
    let Some(degrees) = spec.get("degrees").and_then(Value::as_f64) else {
        bail!("{within}: 'swing' needs 'degrees'");
    };
    let Some(phase) = spec.get("phase").map_or(Some(0.0), Value::as_f64) else {
        bail!("{within}: 'phase' must be a number");
    };
    Ok(swing(part, index, degrees, phase))
}

fn track(part: &str, keys: &[Value], within: &str) -> Result<Track> {
    if keys.is_empty() {
        bail!("{within} has no keyframes");
    }
    let mut frames = Vec::new();
    for key in keys {
        let Some([time, angles]) = key.as_array().map(Vec::as_slice) else {
            bail!("{within}: every key must be [time, [pitch, yaw, roll]]");
        };
        let Some(time) = time.as_f64() else {
            bail!("{within}: key time must be a number");
        };
        let angles = vector(angles, &format!("{within} key"))?;
        frames.push(Keyframe { time, angles });
    }
    frames.sort_by(|a, b| a.time.total_cmp(&b.time));
    Ok(Track {
        part: part.to_owned(),
        keys: frames,
    })
}

/// Write a rig as a manifest pointing at `model_file`, which is expected to hold
/// one model per part, in the rig's own order.
pub fn save(path: &Path, rig: &Rig, model_file: &str, name: &str, clips: &Clips) -> Result<()> {
    let parts = rig.parts.iter().enumerate().map(|(index, part)| {
        // A root hangs off nothing, and says so with the untouched default.
        let attach = match part.parent {
            Some(_) => json!(part.attach.map(tidy)),
            None => json!(part.attach),
        };
        let mut entry = json!({
            "name": part.name,
            "model": format!("{model_file}#{index}"),
            "joint": part.joint.map(tidy),
            "attach": attach,
        });
        if let Some(parent) = &part.parent {
            entry["parent"] = json!(parent);
        }
        entry
    });
    let mut document = json!({"name": name, "parts": parts.collect::<Vec<_>>()});
    if !clips.is_empty() {
        let clips = clips.iter().map(|(name, clip)| {
            let tracks = clip.tracks.iter().map(|track| {
                let keys = track.keys.iter().map(|key| json!([key.time, key.angles]));
                json!({"part": track.part, "keys": keys.collect::<Vec<_>>()})
            });
            let tracks: Vec<Value> = tracks.collect();
            let body = json!({"duration": clip.duration, "loop": clip.looping, "tracks": tracks});
            (name.clone(), body)
        });
        document["clips"] = Value::Object(clips.collect());
    }
    let text = serde_json::to_string_pretty(&document)? + "\n";
    write_bytes(path, text.as_bytes())
}

/// A whole number without its `.0`, as somebody would type a voxel coordinate.
fn tidy(value: f64) -> Value {
    if value.fract() == 0.0 {
        json!(value as i64)
    } else {
        json!(value)
    }
}

fn require<'a>(data: &'a Map<String, Value>, key: &str) -> Result<&'a Value> {
    data.get(key)
        .with_context(|| format!("missing required key '{key}'"))
}

fn string<'a>(data: &'a Map<String, Value>, key: &str) -> Result<&'a str> {
    let value = require(data, key)?;
    let found = value.as_str();
    found.with_context(|| format!("'{key}' must be a string, got {}", text::value(value)))
}

fn array<'a>(data: &'a Map<String, Value>, key: &str) -> Result<&'a [Value]> {
    let value = require(data, key)?;
    let found = value.as_array().map(Vec::as_slice);
    found.with_context(|| format!("'{key}' must be a list, got {}", text::value(value)))
}

fn vector(value: &Value, what: &str) -> Result<Point> {
    let Some([x, y, z]) = value.as_array().map(Vec::as_slice) else {
        bail!("{what} must be a list of three numbers");
    };
    match [x, y, z].map(Value::as_f64) {
        [Some(x), Some(y), Some(z)] => Ok([x, y, z]),
        _ => bail!("{what} must contain only numbers"),
    }
}
