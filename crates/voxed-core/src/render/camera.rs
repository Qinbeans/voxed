//! Where a picture is taken from.

/// Named places to look from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    /// From -y: x runs right, z up.
    Front,
    /// From +y: x runs left, z up.
    Back,
    /// From +x: y runs right, z up.
    Right,
    /// From -x: y runs left, z up.
    Left,
    /// From above: x runs right, y up.
    Top,
    /// From below: x runs right, y down.
    Bottom,
    /// From the front, to the right and above.
    ThreeQuarter,
}

impl View {
    pub fn title(self) -> &'static str {
        match self {
            Self::Front => "FRONT",
            Self::Back => "BACK",
            Self::Right => "RIGHT SIDE",
            Self::Left => "LEFT SIDE",
            Self::Top => "TOP",
            Self::Bottom => "BOTTOM",
            Self::ThreeQuarter => "THREE-QUARTER",
        }
    }

    pub fn camera(self) -> Camera {
        let (yaw, pitch) = match self {
            Self::Front => (0.0, 0.0),
            Self::Back => (180.0, 0.0),
            Self::Right => (90.0, 0.0),
            Self::Left => (-90.0, 0.0),
            Self::Top => (0.0, 90.0),
            Self::Bottom => (0.0, -90.0),
            Self::ThreeQuarter => (35.0, 30.0),
        };
        Camera::new(yaw, pitch)
    }
}

/// An orthographic camera, as three directions in the project's coordinates.
#[derive(Clone, Copy, Debug)]
pub struct Camera {
    pub right: [f64; 3],
    pub up: [f64; 3],
    /// From the model to the viewer.
    pub back: [f64; 3],
}

impl Camera {
    /// Degrees. Yaw 0 looks from the front and 90 from the right; pitch 90 looks straight
    /// down.
    pub fn new(yaw: f64, pitch: f64) -> Self {
        let (yaw_sin, yaw_cos) = sin_cos(yaw);
        let (pitch_sin, pitch_cos) = sin_cos(pitch);
        Self {
            right: [yaw_cos, yaw_sin, 0.0],
            up: [-pitch_sin * yaw_sin, pitch_sin * yaw_cos, pitch_cos],
            back: [pitch_cos * yaw_sin, -pitch_cos * yaw_cos, pitch_sin],
        }
    }

    /// Right, up and towards the viewer, in voxels.
    pub fn project(&self, point: [f64; 3]) -> [f64; 3] {
        [self.right, self.up, self.back].map(|axis| (0..3).map(|i| axis[i] * point[i]).sum())
    }
}

/// Exact at right angles, so that straight views have straight edges.
fn sin_cos(degrees: f64) -> (f64, f64) {
    let turned = degrees.rem_euclid(360.0);
    if turned % 90.0 == 0.0 {
        return [(0.0, 1.0), (1.0, 0.0), (0.0, -1.0), (-1.0, 0.0)][(turned / 90.0) as usize];
    }
    degrees.to_radians().sin_cos()
}
