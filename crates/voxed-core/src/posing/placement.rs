//! A part's place in a pose: turned, then moved.

use super::sin_cos;
use crate::document::{Pose, Position, Project, Stand};
use crate::error::Result;
use crate::voxels::Bounds;

/// Takes a position as modelled to where it is in the pose.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placement {
    /// The turn, as rows.
    turn: [[f64; 3]; 3],
    shift: [f64; 3],
}

impl Default for Placement {
    /// As modelled.
    fn default() -> Self {
        Self {
            turn: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            shift: [0.0; 3],
        }
    }
}

impl Placement {
    fn of(stand: &Stand, joint: Position) -> Self {
        let turn = (0..3).fold(Self::default().turn, |turn, axis| {
            times(about(axis, stand.turn[axis]), turn)
        });
        let turned = apply(turn, joint);
        Self {
            turn,
            shift: std::array::from_fn(|i| joint[i] - turned[i] + stand.shift[i]),
        }
    }

    /// First `inner`, then this.
    fn after(&self, inner: &Self) -> Self {
        Self {
            turn: times(self.turn, inner.turn),
            shift: self.position(inner.shift),
        }
    }

    pub fn position(&self, position: Position) -> Position {
        let turned = apply(self.turn, position);
        std::array::from_fn(|i| turned[i] + self.shift[i])
    }

    pub fn direction(&self, direction: [f64; 3]) -> [f64; 3] {
        apply(self.turn, direction)
    }

    /// From the pose back to as modelled.
    pub fn inverse(&self) -> Self {
        let turn = std::array::from_fn(|i| std::array::from_fn(|k| self.turn[k][i]));
        Self {
            turn,
            shift: apply(turn, self.shift).map(|n| -n),
        }
    }

    /// The cells a box of cells reaches into.
    pub fn bounds(&self, bounds: &Bounds) -> Bounds {
        let corners = (0..8).map(|corner| {
            self.position(std::array::from_fn(|i| {
                f64::from([bounds.min, bounds.max][corner >> i & 1][i])
            }))
        });
        Bounds::around(corners).unwrap_or_default()
    }
}

/// Each part's place, in the order of the project's list. A pose that names nothing gives the
/// model as it is.
pub fn placements(project: &Project, pose: &Pose) -> Result<Vec<Placement>> {
    let mut placed = vec![Placement::default(); project.parts.len()];
    if pose.is_empty() {
        return Ok(placed);
    }
    for number in project.branch(project.root()?) {
        let part = &project.parts[number];
        let own = pose
            .get(&part.name)
            .map_or_else(Placement::default, |stand| {
                Placement::of(stand, project.joint(part))
            });
        placed[number] = match project.seat(part) {
            Some((parent, _)) => placed[parent].after(&own),
            None => own,
        };
    }
    Ok(placed)
}

fn apply(turn: [[f64; 3]; 3], [x, y, z]: [f64; 3]) -> [f64; 3] {
    turn.map(|[a, b, c]| a * x + b * y + c * z)
}

fn times(a: [[f64; 3]; 3], b: [[f64; 3]; 3]) -> [[f64; 3]; 3] {
    std::array::from_fn(|i| std::array::from_fn(|k| (0..3).map(|n| a[i][n] * b[n][k]).sum()))
}

/// Counter-clockwise with the axis pointing at the viewer.
fn about(axis: usize, degrees: f64) -> [[f64; 3]; 3] {
    let (sin, cos) = sin_cos(degrees);
    match axis {
        0 => [[1.0, 0.0, 0.0], [0.0, cos, -sin], [0.0, sin, cos]],
        1 => [[cos, 0.0, sin], [0.0, 1.0, 0.0], [-sin, 0.0, cos]],
        _ => [[cos, -sin, 0.0], [sin, cos, 0.0], [0.0, 0.0, 1.0]],
    }
}
