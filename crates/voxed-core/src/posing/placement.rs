//! A part's place in a pose: turned, then moved.

use super::sin_cos;
use crate::document::{Key, Pose, Position, Project, Stand};
use crate::error::Result;
use crate::shapes;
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

    /// The three rows of a matrix that does the same: a turn, and a move in the last column.
    pub fn rows(&self) -> [f64; 12] {
        std::array::from_fn(|i| match i % 4 {
            3 => self.shift[i / 4],
            column => self.turn[i / 4][column],
        })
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

/// The same stand for a part that was turned by quarters around the y axis itself.
pub fn turned(stand: &Stand, quarters: u8) -> Stand {
    if quarters.is_multiple_of(4) {
        return *stand;
    }
    // Half a turn swaps no axes, so their order stays right.
    let turn = if quarters % 4 == 2 || is_about_one_axis(stand) {
        shapes::turn(quarters, stand.turn)
    } else {
        // Around several axes in the same order, the angles have to be worked out again.
        let quarter = about(1, f64::from(quarters) * 90.0);
        let back = about(1, f64::from(quarters) * -90.0);
        let own = Placement::of(stand, [0.0; 3]).turn;
        angles(times(times(quarter, own), back))
    };
    Stand {
        // Not -0.
        turn: turn.map(|n| n + 0.0),
        shift: shapes::turn(quarters, stand.shift).map(|n| n + 0.0),
    }
}

fn is_about_one_axis(stand: &Stand) -> bool {
    stand.turn.iter().filter(|n| **n != 0.0).count() <= 1
}

/// The same for the keys of a clip. The same turn can be written in several ways, so each key
/// gets the one nearest to the key before, or the part would spin on its way there.
pub fn turned_track(keys: &mut [Key], quarters: u8) {
    let mut before: Option<[f64; 3]> = None;
    for key in keys {
        let old = key.stand();
        let new = turned(&old, quarters);
        key.shift = new.shift;
        key.turn = match before {
            Some(before) if quarters % 2 == 1 && !is_about_one_axis(&old) => {
                nearest(new.turn, before)
            }
            _ => new.turn,
        };
        before = Some(key.turn);
    }
}

fn nearest(turn: [f64; 3], to: [f64; 3]) -> [f64; 3] {
    let [x, y, z] = turn;
    let ways = [turn, [x + 180.0, 180.0 - y, z + 180.0]].map(|way| {
        std::array::from_fn(|i| {
            let near = way[i] + ((to[i] - way[i]) / 360.0).round() * 360.0;
            // As far as a turn may go.
            if near.abs() > 360.0 {
                way[i] % 360.0
            } else {
                near
            }
        })
    });
    let far = |way: &[f64; 3]| -> f64 { (0..3).map(|i| (way[i] - to[i]).abs()).sum() };
    let [one, other] = ways;
    if far(&other) < far(&one) { other } else { one }
}

/// Degrees about x, then y, then z that make this turn, to a millionth.
fn angles(turn: [[f64; 3]; 3]) -> [f64; 3] {
    let [[xx, xy, _], [yx, yy, _], [zx, zy, zz]] = turn;
    let y = (-zx).clamp(-1.0, 1.0).asin();
    let (x, z) = if zx.abs() < 1.0 - 1e-9 {
        (zy.atan2(zz), yx.atan2(xx))
    } else {
        // x and z turn about the same line, so z does it all.
        (0.0, (-xy).atan2(yy))
    };
    [x, y, z].map(|n| (n.to_degrees() * 1e6).round() / 1e6)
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
