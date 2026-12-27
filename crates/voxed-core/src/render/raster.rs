//! Fill the triangles of meshes into a picture, nearest first.

use super::{Camera, Image};
use crate::document::Palette;
use crate::mesh::{FACES, Face, Mesh, OPENNESS};
use crate::posing::Placement;

/// Voxel edges are drawn once a voxel is this many pixels wide; below that they are a blur.
const SMALLEST_GRID: f64 = 5.0;

/// Slack on triangle edges, in pixels. Where a long edge meets the middle of its neighbour's,
/// rounding would otherwise leave pinholes.
const SLACK: f64 = 1e-3;

pub struct Frame<'a> {
    pub camera: &'a Camera,
    /// The point drawn in the middle.
    pub center: [f64; 3],
    /// Pixels to a voxel.
    pub scale: f64,
    pub grid: bool,
}

impl Frame<'_> {
    /// Where a point lands in a square picture, in pixels right and down.
    pub fn place(&self, point: [f64; 3], side: u32) -> [f64; 2] {
        let [x, y, _] = self.camera.project(point);
        let [center_x, center_y, _] = self.camera.project(self.center);
        let middle = f64::from(side) / 2.0;
        [
            middle + (x - center_x) * self.scale,
            middle - (y - center_y) * self.scale,
        ]
    }
}

struct Corner {
    /// Pixels right and down, and nearness.
    at: [f64; 3],
    light: f32,
    /// Position along the face, in voxels.
    along: [f64; 2],
}

/// Draw meshes that may hide each other, each in its place.
pub fn draw(image: &mut Image, meshes: &[(&Mesh, Placement)], palette: &Palette, frame: &Frame) {
    let mut nearness = vec![f64::NEG_INFINITY; image.pixels.len()];
    for (mesh, placement) in meshes {
        draw_mesh(image, &mut nearness, mesh, placement, palette, frame);
    }
}

fn draw_mesh(
    image: &mut Image,
    nearness: &mut [f64],
    mesh: &Mesh,
    placement: &Placement,
    palette: &Palette,
    frame: &Frame,
) {
    let sides = FACES
        .each_ref()
        .map(|face| Side::of(face, placement, frame));
    let center = frame.camera.project(frame.center);
    let middle = [f64::from(image.width) / 2.0, f64::from(image.height) / 2.0];
    for quad in &mesh.quads {
        let face = &FACES[usize::from(quad.face)];
        let Some(side) = &sides[usize::from(quad.face)] else {
            continue;
        };
        let corners: [Corner; 4] = std::array::from_fn(|i| {
            let corner = quad.corners[i];
            let [x, y, near] = frame
                .camera
                .project(placement.position(corner.map(f64::from)));
            Corner {
                at: [
                    middle[0] + (x - center[0]) * frame.scale,
                    middle[1] - (y - center[1]) * frame.scale,
                    near,
                ],
                light: OPENNESS[usize::from(quad.light[i])],
                along: [f64::from(corner[face.u]), f64::from(corner[face.v])],
            }
        });
        let paint = Paint {
            color: palette.rgb(quad.color).map(f32::from),
            shade: side.shade,
            grid: side.grid,
        };
        for triangle in quad.triangles() {
            let corners = triangle.map(|i| &corners[i]);
            fill(image, nearness, corners, &paint);
        }
    }
}

/// What all faces that point one way have in common.
struct Side {
    shade: f32,
    grid: [Option<f64>; 2],
}

impl Side {
    /// `None` when the viewer sees their backs.
    fn of(face: &Face, placement: &Placement, frame: &Frame) -> Option<Self> {
        let along = |axis: usize, length: f64| {
            placement.direction(std::array::from_fn(
                |i| if i == axis { length } else { 0.0 },
            ))
        };
        let out = along(face.axis, if face.positive { 1.0 } else { -1.0 });
        let [_, _, towards] = frame.camera.project(out);
        if towards <= 1e-9 {
            return None;
        }
        // Light comes from where it does for a part that is not turned; between two sides, it
        // is between theirs.
        let lit = FACES.iter().map(|other| {
            let share = out[other.axis];
            let share = if other.positive { share } else { -share };
            (share.max(0.0) * share.max(0.0)) as f32 * other.shade
        });
        Some(Self {
            shade: lit.sum(),
            grid: [face.u, face.v].map(|axis| {
                // How many pixels one voxel along this axis covers.
                let [right, up, _] = frame.camera.project(along(axis, 1.0));
                let pixels = right.hypot(up) * frame.scale;
                (frame.grid && pixels >= SMALLEST_GRID).then_some(pixels)
            }),
        })
    }
}

struct Paint {
    color: [f32; 3],
    shade: f32,
    /// Pixels to a voxel along the face, where edges are wanted.
    grid: [Option<f64>; 2],
}

fn fill(image: &mut Image, nearness: &mut [f64], corners: [&Corner; 3], paint: &Paint) {
    let [a, b, c] = corners.map(|corner| corner.at);
    let area = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
    if area.abs() < 1e-9 {
        return;
    }
    let span = |axis: usize, most: u32| {
        let low = a[axis].min(b[axis]).min(c[axis]).floor().max(0.0);
        let high = a[axis]
            .max(b[axis])
            .max(c[axis])
            .ceil()
            .min(f64::from(most));
        low as usize..high.max(0.0) as usize
    };
    // A pixel's share of each corner; negative means outside the opposite edge.
    let edge = |from: [f64; 3], to: [f64; 3], x: f64, y: f64| {
        ((to[0] - from[0]) * (y - from[1]) - (to[1] - from[1]) * (x - from[0])) / area
    };
    let slack = |from: [f64; 3], to: [f64; 3]| {
        -SLACK * (to[0] - from[0]).hypot(to[1] - from[1]) / area.abs()
    };
    let slacks = [slack(b, c), slack(c, a), slack(a, b)];
    let width = image.width as usize;
    for row in span(1, image.height) {
        for column in span(0, image.width) {
            let (x, y) = (column as f64 + 0.5, row as f64 + 0.5);
            let share = [edge(b, c, x, y), edge(c, a, x, y), edge(a, b, x, y)];
            if (0..3).any(|i| share[i] < slacks[i]) {
                continue;
            }
            let near: f64 = (0..3).map(|i| share[i] * corners[i].at[2]).sum();
            let index = row * width + column;
            if near <= nearness[index] {
                continue;
            }
            nearness[index] = near;
            let light: f32 = (0..3).map(|i| share[i] as f32 * corners[i].light).sum();
            let mut color = paint.color.map(|channel| channel * light * paint.shade);
            let on_edge = (0..2).any(|axis| {
                paint.grid[axis].is_some_and(|pixels| {
                    let along: f64 = (0..3).map(|i| share[i] * corners[i].along[axis]).sum();
                    (along - along.round()).abs() * pixels < 1.0
                })
            });
            if on_edge {
                // Towards grey, which shows on black as well as on white.
                color = color.map(|channel| channel * 0.72 + 26.0);
            }
            image.pixels[index] = color.map(|channel| channel.round().clamp(0.0, 255.0) as u8);
        }
    }
}
