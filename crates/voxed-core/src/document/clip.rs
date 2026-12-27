//! Clips: parts moving over time, such as a reload.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{Pose, Stand, check_name};
use crate::config::limits::{MAX_DURATION, MAX_MARKERS};
use crate::error::{Error, Result};

/// One part's keys, first to last.
pub type Track = Vec<Key>;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Clip {
    /// In seconds.
    pub duration: f64,
    #[serde(default, rename = "loop", skip_serializing_if = "std::ops::Not::not")]
    pub looping: bool,
    /// By part. The others stay as they are, on top of what they sit on.
    pub tracks: BTreeMap<String, Track>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub markers: Vec<Marker>,
}

/// How a part stands at one moment.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct Key {
    /// Seconds from the start of the clip.
    pub at: f64,
    /// As in a pose: degrees about the x, y and z axis around the part's joint. Default: none.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub turn: [f64; 3],
    /// As in a pose: voxels along x, y and z from where the part is modelled. Default: none.
    #[serde(default, rename = "move", skip_serializing_if = "is_zero")]
    pub shift: [f64; 3],
    /// How it goes on to the next key. Default: linear.
    #[serde(default, skip_serializing_if = "Then::is_linear")]
    pub then: Then,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(inline)]
pub enum Then {
    /// At one speed.
    #[default]
    Linear,
    /// Starts and ends slowly.
    Ease,
    /// Starts slowly, as something that falls.
    EaseIn,
    /// Ends slowly.
    EaseOut,
    /// Stays, and is at the next key at once when its time comes.
    Hold,
}

/// A named moment, for sounds and effects.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct Marker {
    /// Such as "magazine_out". Several may have the same name.
    pub name: String,
    /// Seconds from the start of the clip.
    pub at: f64,
}

fn is_zero(values: &[f64; 3]) -> bool {
    *values == [0.0; 3]
}

impl Then {
    fn is_linear(&self) -> bool {
        *self == Self::Linear
    }

    /// How far it has got at a share of the time, both from 0 to 1.
    pub fn progress(self, share: f64) -> f64 {
        match self {
            Self::Linear => share,
            Self::Ease => share * share * (3.0 - 2.0 * share),
            Self::EaseIn => share * share,
            Self::EaseOut => share * (2.0 - share),
            Self::Hold => 0.0,
        }
    }
}

impl Key {
    pub fn stand(&self) -> Stand {
        Stand {
            turn: self.turn,
            shift: self.shift,
        }
    }

    /// Between this key and the next, at a share of the time from 0 to 1.
    pub fn towards(&self, next: &Self, share: f64) -> Stand {
        let done = self.then.progress(share);
        let between = |from: [f64; 3], to: [f64; 3]| {
            std::array::from_fn(|i| from[i] + (to[i] - from[i]) * done)
        };
        Stand {
            turn: between(self.turn, next.turn),
            shift: between(self.shift, next.shift),
        }
    }
}

impl Clip {
    /// How the parts stand at a time. Before a part's first key it stands as in that one, and
    /// after its last as in the last. A clip that loops starts again at its end.
    pub fn pose(&self, time: f64) -> Pose {
        let time = match self.looping {
            true => time.rem_euclid(self.duration),
            false => time,
        };
        let tracks = self.tracks.iter();
        let stands = tracks.filter_map(|(part, keys)| Some((part.clone(), stand(keys, time)?)));
        stands.collect()
    }

    /// Everything but whether the parts are there.
    pub fn check(&self) -> Result<()> {
        if !(self.duration > 0.0 && self.duration <= MAX_DURATION) {
            return Err(Error::invalid(format!(
                "duration {} is not allowed: use more than 0 and at most {MAX_DURATION} seconds",
                self.duration
            )));
        }
        if self.tracks.is_empty() {
            return Err(Error::invalid(
                "tracks is empty: give at least one part its keys, such as {\"stock\": [{\"at\": \
                 0}, {\"at\": 0.5, \"turn\": [0, 0, 180]}]}",
            ));
        }
        for (part, keys) in &self.tracks {
            self.check_track(keys)
                .map_err(|error| error.within(format!("part {part:?}")))?;
        }
        if self.markers.len() > MAX_MARKERS {
            return Err(Error::too_large(format!(
                "a clip has at most {MAX_MARKERS} markers, not {}",
                self.markers.len()
            )));
        }
        for marker in &self.markers {
            check_name("marker", &marker.name)?;
            self.check_time(marker.at)
                .map_err(|error| error.within(format!("marker {:?}", marker.name)))?;
        }
        Ok(())
    }

    fn check_track(&self, keys: &[Key]) -> Result<()> {
        if keys.is_empty() {
            return Err(Error::invalid(
                "it has no keys: leave the part out if it does not move",
            ));
        }
        for (number, key) in keys.iter().enumerate() {
            let check = self.check_time(key.at).and(key.stand().check());
            check.map_err(|error| error.within(format!("key {}", number + 1)))?;
        }
        if let Some(pair) = keys.windows(2).find(|pair| pair[0].at >= pair[1].at) {
            return Err(Error::invalid(format!(
                "keys must go forward in time, each at another moment, but {} is followed by {}. \
                 For a jump, use \"then\": \"hold\" on the key before it",
                pair[0].at, pair[1].at
            )));
        }
        Ok(())
    }

    pub fn check_time(&self, at: f64) -> Result<()> {
        if (0.0..=self.duration).contains(&at) {
            return Ok(());
        }
        Err(Error::invalid(format!(
            "at {at} is not in the clip, which goes from 0 to {} seconds",
            self.duration
        )))
    }
}

fn stand(keys: &[Key], time: f64) -> Option<Stand> {
    let after = keys.iter().position(|key| key.at > time);
    Some(match after {
        None => keys.last()?.stand(),
        Some(0) => keys[0].stand(),
        Some(next) => {
            let (from, to) = (&keys[next - 1], &keys[next]);
            from.towards(to, (time - from.at) / (to.at - from.at))
        }
    })
}
