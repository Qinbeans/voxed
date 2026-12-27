//! What to look at: which parts, in which pose, and with which ones exchanged.

use std::collections::{BTreeMap, HashSet};
use std::sync::Arc;

use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::Value;

use crate::config::limits::MAX_FRAMES;
use crate::document::{Pose, Project, Seat};
use crate::editor::Version;
use crate::error::{Error, Result, list};
use crate::input;
use crate::operations::{Arrival, add_from, exchange, free_name};
use crate::posing::placements;
use crate::render::Scene;

/// Moments in a strip when nobody says which.
const STRIP: usize = 8;

/// Left out, everything is shown as it is modelled.
#[derive(Clone, Debug, Default)]
pub struct Look {
    /// See [`read_pose`].
    pub pose: Option<Value>,
    /// Only these parts.
    pub parts: Vec<String>,
    /// All parts but these and what sits on them.
    pub hide: Vec<String>,
    /// By part or point: a [`PartFile`] or only its file, to see it there, or null to see the
    /// model without what is there.
    pub with: BTreeMap<String, Value>,
    /// A clip, whose parts stand as it says and not as the pose does.
    pub clip: Option<String>,
    /// The one moment of it to show, in seconds.
    pub at: Option<f64>,
    /// Several moments, for a strip. Without `at` and these, it is shown from start to end.
    pub times: Vec<f64>,
}

/// A part in another project.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct PartFile {
    /// A .voxed.json file.
    pub file: String,
    /// Default: the one that sits on nothing there.
    #[serde(default)]
    pub from_part: Option<String>,
}

/// The model with parts exchanged, only to look at it.
#[derive(Default)]
pub struct Exchanged {
    /// `None` when nothing is.
    pub version: Option<Version>,
    pub arrivals: Vec<Arrival>,
    /// Parts to leave out.
    pub gone: Vec<String>,
}

fn part_file(key: &str, given: &Value) -> Result<Option<PartFile>> {
    match given {
        Value::Null => Ok(None),
        Value::String(file) => Ok(Some(PartFile {
            file: file.clone(),
            from_part: None,
        })),
        Value::Object(_) => input::read(given.clone())
            .map(Some)
            .map_err(|error| error.within(format!("with {key:?}"))),
        _ => Err(Error::invalid(format!(
            "with {key:?} must be a project file such as \"parts/barrel.voxed.json\", or \
             {{\"file\": ..., \"from_part\": ...}}, or null to leave the part out"
        ))),
    }
}

/// `read` gets the project in a file.
pub fn exchanged(
    version: &Version,
    look: &Look,
    mut read: impl FnMut(&str) -> Result<Arc<Project>>,
) -> Result<Exchanged> {
    let mut done = Exchanged::default();
    if look.with.is_empty() {
        return Ok(done);
    }
    let mut project = version.project.clone();
    // A part before what sits on it, and points last: they may be on a part that is new.
    let mut keys: Vec<&String> = look.with.keys().collect();
    let order = project.branch(project.root()?);
    keys.sort_by_key(|key| {
        let part = order.iter().position(|n| project.parts[*n].name == **key);
        part.unwrap_or(usize::MAX)
    });
    for key in keys {
        let within = |error: Error| error.within(format!("with {key:?}"));
        let given = part_file(key, &look.with[key])?;
        let (part, seat) = find(&project, key).map_err(|error| {
            let mut arrivals = done.arrivals.iter();
            let left = arrivals.find(|arrival| arrival.left_off.contains(key));
            within(left.map_or(error, |arrival| {
                Error::conflict(format!(
                    "the new {:?} has no point for part {key:?}, so it is left off; name the \
                     point to put it on instead",
                    arrival.part
                ))
            }))
        })?;
        match (given, part) {
            (None, Some(part)) => done.gone.push(part),
            (None, None) => {}
            (Some(new), part) => {
                let source = read(&new.file).map_err(within)?;
                let from_part = new.from_part.as_deref();
                let arrival = match part {
                    Some(part) => exchange(&mut project, &part, &source, from_part),
                    None => {
                        let taken = |name: &str| project.part_index(name).is_ok();
                        let name = match taken(&seat.point) {
                            true => free_name(&seat.point, taken),
                            false => seat.point.clone(),
                        };
                        add_from(&mut project, &name, &seat, &source, from_part)
                    }
                };
                done.arrivals.push(arrival.map_err(within)?);
            }
        }
    }
    if !done.arrivals.is_empty() {
        done.version = Some(Version::of(project)?);
    }
    Ok(done)
}

/// The part that a name stands for: its own, or that of the point it sits on, which may be
/// written `part/point`. An empty point gives only the seat.
fn find(project: &Project, key: &str) -> Result<(Option<String>, Seat)> {
    if let Ok(number) = project.part_index(key) {
        let seat = project.parts[number].on.clone();
        let seat = seat.unwrap_or_else(|| Seat {
            part: key.to_owned(),
            point: String::new(),
        });
        return Ok((Some(key.to_owned()), seat));
    }
    let full = |part: &str, point: &str| format!("{part}/{point}");
    let points: Vec<Seat> = project
        .points()
        .filter(|(part, point)| point.name == key || full(&part.name, &point.name) == key)
        .map(|(part, point)| Seat {
            part: part.name.clone(),
            point: point.name.clone(),
        })
        .collect();
    let [seat] = &points[..] else {
        return Err(if points.is_empty() {
            let parts = project.parts.iter().map(|part| part.name.clone());
            let points = project.points().map(|(part, p)| full(&part.name, &p.name));
            Error::not_found(format!(
                "there is no part or point with this name. Parts: {}. Points: {}",
                list(parts),
                list(points)
            ))
        } else {
            let names = points.iter().map(|seat| full(&seat.part, &seat.point));
            Error::conflict(format!(
                "several parts have a point with this name: use one of {}",
                list(names)
            ))
        });
    };
    let sitting = project.parts.iter().filter(|p| p.on.as_ref() == Some(seat));
    let sitting: Vec<&String> = sitting.map(|part| &part.name).collect();
    if sitting.len() > 1 {
        return Err(Error::conflict(format!(
            "{} sit on this point: name one of them instead",
            list(sitting)
        )));
    }
    Ok((sitting.first().map(|name| (*name).clone()), seat.clone()))
}

/// A pose as asked for: its name, or its own `{part: {turn, move}}`.
pub fn read_pose(project: &Project, pose: Option<&Value>) -> Result<Pose> {
    match pose {
        None | Some(Value::Null) => Ok(Pose::new()),
        Some(Value::String(name)) => Ok(project.pose(name)?.clone()),
        Some(given @ Value::Object(_)) => {
            let pose = input::read(given.clone()).map_err(|error| error.within("pose"))?;
            project
                .check_pose(&pose)
                .map_err(|error| error.within("pose"))?;
            Ok(pose)
        }
        Some(_) => Err(Error::invalid(
            "pose must be the name of a pose, or one written out, such as \
             {\"stock\": {\"turn\": [0, 0, 180]}}",
        )),
    }
}

/// Which parts to show, as places in the project's list.
fn shown(project: &Project, look: &Look, gone: &[String]) -> Result<Vec<usize>> {
    if !look.parts.is_empty() && !look.hide.is_empty() {
        return Err(Error::invalid(
            "give parts or hide, but not both: parts shows only the ones named, hide all others",
        ));
    }
    if !look.parts.is_empty() {
        let parts = look.parts.iter().map(|name| project.part_index(name));
        let mut parts = parts.collect::<Result<Vec<usize>>>()?;
        parts.retain(|part| !gone.contains(&project.parts[*part].name));
        if parts.is_empty() {
            return Err(Error::invalid(
                "nothing is left to show: with leaves out every one of parts",
            ));
        }
        return Ok(parts);
    }
    let mut hidden = HashSet::new();
    // What sat on a part that is gone too may be left off already.
    let gone = gone.iter().filter(|name| project.part_index(name).is_ok());
    for name in look.hide.iter().chain(gone) {
        hidden.extend(project.branch(project.part_index(name)?));
    }
    let mut parts: Vec<usize> = (0..project.parts.len()).collect();
    parts.retain(|part| !hidden.contains(part));
    if parts.is_empty() {
        return Err(Error::invalid(
            "nothing is left to show: hide leaves out the parts named and all that sits on them. \
             Use parts to name the ones to show instead",
        ));
    }
    Ok(parts)
}

/// The moments of a clip that a strip shows, each with the markers since the one before.
pub fn moments(project: &Project, look: &Look) -> Result<Vec<(f64, Vec<String>)>> {
    let Some(name) = &look.clip else {
        return Err(Error::invalid(
            "at and times are moments of a clip: give clip too",
        ));
    };
    let clip = project.clip(name)?;
    let times = if look.times.is_empty() {
        // One that loops ends where it starts.
        let gaps = if clip.looping { STRIP } else { STRIP - 1 };
        (0..STRIP)
            .map(|n| clip.duration * n as f64 / gaps as f64)
            .collect()
    } else {
        look.times.clone()
    };
    if times.len() > MAX_FRAMES {
        return Err(Error::too_large(format!(
            "a strip shows at most {MAX_FRAMES} moments, not {}",
            times.len()
        )));
    }
    let mut before = f64::NEG_INFINITY;
    let mut moments = Vec::new();
    for at in times {
        clip.check_time(at)?;
        let passed = clip.markers.iter().filter(|m| m.at > before && m.at <= at);
        moments.push((at, passed.map(|marker| marker.name.clone()).collect()));
        before = at;
    }
    Ok(moments)
}

/// `exchanged` and `gone` as in [`Exchanged`], and `at` a moment of the clip.
pub fn scene<'a>(
    version: &'a Version,
    exchanged: Option<&'a Version>,
    look: &Look,
    gone: &[String],
    at: Option<f64>,
) -> Result<Scene<'a>> {
    let before = &version.project;
    let version = exchanged.unwrap_or(version);
    let project = &version.project;
    let shown = shown(project, look, gone)?;
    let mut pose = match &look.pose {
        // Only about parts that were left off, so nothing is posed.
        Some(Value::String(name))
            if before.poses.contains_key(name) && !project.poses.contains_key(name) =>
        {
            Pose::new()
        }
        pose => read_pose(project, pose.as_ref())?,
    };
    if let (Some(name), Some(at)) = (&look.clip, at) {
        // Not there any more when it was only about parts that were left off.
        if project.clips.contains_key(name) || !before.clips.contains_key(name) {
            pose.extend(project.clip(name)?.pose(at));
        }
    }
    let places = placements(project, &pose)?;
    let meshes = version.meshes()?;
    let mut points = Vec::new();
    for part in &shown {
        let part = (&project.parts[*part], places[*part]);
        points.extend(part.0.points.iter().map(|point| {
            // The part's name only where the point's does not say enough.
            let same = project
                .points()
                .filter(|(_, other)| other.name == point.name);
            let name = match same.count() {
                1 => point.name.clone(),
                _ => format!("{}/{}", part.0.name, point.name),
            };
            (name, part.1.position(point.position))
        }));
    }
    Ok(Scene {
        palette: &project.palette,
        meshes: shown
            .iter()
            .map(|part| (&meshes[*part], places[*part]))
            .collect(),
        points,
    })
}
