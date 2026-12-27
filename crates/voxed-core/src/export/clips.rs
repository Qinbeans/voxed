//! Clips for a rig. Readers only go straight from one key to the next, so holding and easing
//! are written out as more keys.

use serde_json::{Map, Value, json};

use super::points::numbers;
use crate::document::{Clip, Key, Position, Project, Stand, Then};

/// Straight pieces that stand for an eased step.
const PIECES: usize = 16;
/// How long a jump takes, in seconds: a reader could not tell two keys at one time apart.
const JUMP: f64 = 0.001;

/// The clips, with only the tracks of parts for which `there` holds.
pub fn clips(project: &Project, there: impl Fn(&str) -> bool) -> Map<String, Value> {
    let clips = project.clips.iter().filter_map(|(name, clip)| {
        let tracks = clip.tracks.iter().filter(|(part, _)| there(part));
        let tracks: Vec<Value> = tracks.map(|(part, keys)| track(part, keys)).collect();
        (!tracks.is_empty()).then(|| (name.clone(), entry(clip, tracks)))
    });
    clips.collect()
}

fn entry(clip: &Clip, tracks: Vec<Value>) -> Value {
    let mut entry = json!({
        "duration": number(clip.duration),
        "loop": clip.looping,
        "tracks": tracks,
    });
    if !clip.markers.is_empty() {
        let markers = clip.markers.iter();
        let markers: Vec<Value> = markers
            .map(|marker| json!({"name": marker.name, "at": number(marker.at)}))
            .collect();
        entry["markers"] = json!(markers);
    }
    entry
}

fn track(part: &str, keys: &[Key]) -> Value {
    let steps = straight(keys);
    let list = |of: fn(&Stand) -> Position| -> Vec<Value> {
        let values = steps.iter().map(|(at, stand)| (*at, of(stand)));
        let mut values: Vec<(f64, Position)> = values.collect();
        if values.iter().all(|(_, value)| *value == values[0].1) {
            values.truncate(1);
        }
        let shown = values
            .into_iter()
            .map(|(at, value)| json!([number(at), numbers(value.map(rounded))]));
        shown.collect()
    };
    let mut track = json!({"part": part, "keys": list(|stand| stand.turn)});
    if steps.iter().any(|(_, stand)| stand.shift != [0.0; 3]) {
        track["moves"] = json!(list(|stand| stand.shift));
    }
    track
}

/// Moments between which a part goes straight.
fn straight(keys: &[Key]) -> Vec<(f64, Stand)> {
    let mut steps: Vec<(f64, Stand)> = keys[..1].iter().map(|key| (key.at, key.stand())).collect();
    for pair in keys.windows(2) {
        let (from, to) = (&pair[0], &pair[1]);
        let span = to.at - from.at;
        match from.then {
            _ if from.stand() == to.stand() => {}
            Then::Linear => {}
            Then::Hold => steps.push((to.at - JUMP.min(span / 2.0), from.stand())),
            Then::Ease | Then::EaseIn | Then::EaseOut => {
                steps.extend((1..PIECES).map(|piece| {
                    let share = piece as f64 / PIECES as f64;
                    (from.at + span * share, from.towards(to, share))
                }));
            }
        }
        steps.push((to.at, to.stand()));
    }
    steps
}

fn rounded(number: f64) -> f64 {
    (number * 1e4).round() / 1e4
}

fn number(value: f64) -> Value {
    let value = rounded(value);
    match value.fract() {
        0.0 => json!(value as i64),
        _ => json!(value),
    }
}
