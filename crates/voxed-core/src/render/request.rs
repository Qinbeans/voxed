//! Pictures as asked for in tool calls and on the command line.

use schemars::JsonSchema;
use serde::Deserialize;

use super::{Angle, PictureOptions, View};
use crate::error::{Error, Result};

const SHEET_SIZE: u32 = 1024;
const VIEW_SIZE: u32 = 768;
const STRIP_SIZE: u32 = 1536;

/// What to show: one view, or a sheet of four.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(inline)]
pub enum Shot {
    Sheet,
    Front,
    Back,
    Left,
    Right,
    Top,
    Bottom,
    ThreeQuarter,
}

impl Shot {
    fn angle(self) -> Angle {
        Angle::View(match self {
            Self::Sheet => return Angle::Sheet,
            Self::Front => View::Front,
            Self::Back => View::Back,
            Self::Left => View::Left,
            Self::Right => View::Right,
            Self::Top => View::Top,
            Self::Bottom => View::Bottom,
            Self::ThreeQuarter => View::ThreeQuarter,
        })
    }
}

/// Left out, everything has a sensible default: a sheet of four views.
#[derive(Clone, Debug, Default)]
pub struct PictureRequest {
    pub view: Option<Shot>,
    /// Instead of `view`: degrees, as for [`Camera::new`](super::Camera::new).
    pub yaw: Option<f64>,
    pub pitch: Option<f64>,
    pub zoom: Option<f64>,
    pub look_at: Option<[f64; 3]>,
    pub size: Option<u32>,
    pub grid: bool,
    pub points: bool,
}

impl PictureRequest {
    /// For several moments beside each other: from the right side unless it says otherwise.
    pub fn strip_options(&self) -> Result<PictureOptions> {
        if self.view == Some(Shot::Sheet) {
            return Err(Error::invalid(
                "a strip shows every moment from one side: give view one of the others, or at \
                 for a sheet of one moment",
            ));
        }
        let is_free = self.yaw.is_some() || self.pitch.is_some();
        let view = self.view.or((!is_free).then_some(Shot::Right));
        Self {
            view,
            size: self.size.or(Some(STRIP_SIZE)),
            ..self.clone()
        }
        .options()
    }

    pub fn options(&self) -> Result<PictureOptions> {
        let angle = match (self.view, self.yaw, self.pitch) {
            (None, None, None) => Angle::Sheet,
            (Some(shot), None, None) => shot.angle(),
            (None, yaw, pitch) => Angle::Free {
                yaw: yaw.unwrap_or(0.0),
                pitch: pitch.unwrap_or(0.0),
            },
            _ => {
                return Err(Error::invalid(
                    "give either view, or yaw and pitch for any other angle, but not both",
                ));
            }
        };
        let size = match angle {
            Angle::Sheet => SHEET_SIZE,
            _ => VIEW_SIZE,
        };
        Ok(PictureOptions {
            angle,
            zoom: self.zoom.unwrap_or(1.0),
            look_at: self.look_at,
            size: self.size.unwrap_or(size),
            grid: self.grid,
            points: self.points,
        })
    }
}
