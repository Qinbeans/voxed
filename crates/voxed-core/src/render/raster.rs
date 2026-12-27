//! Fill a mesh's triangles into a picture, nearest first.

use super::{Camera, Image};
use crate::document::Palette;
use crate::mesh::{FACES, Mesh, Quad};

/// Brightness by how open a corner is, from tucked away to free.
const OPENNESS: [f32; 4] = [0.55, 0.72, 0.86, 1.0];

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

pub fn draw(image: &mut Image, mesh: &Mesh, palette: &Palette, frame: &Frame) {
    let mut nearness = vec![f64::NEG_INFINITY; image.pixels.len()];
    let center = frame.camera.project(frame.center);
    let middle = [f64::from(image.width) / 2.0, f64::from(image.height) / 2.0];
    for quad in &mesh.quads {
        let face = &FACES[usize::from(quad.face)];
        let towards = frame.camera.back[face.axis];
        if (if face.positive { towards } else { -towards }) <= 1e-9 {
            continue;
        }
        let corners: [Corner; 4] = std::array::from_fn(|i| {
            let corner = quad.corners[i];
            let [x, y, near] = frame.camera.project(corner.map(f64::from));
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
            shade: face.shade,
            grid: [face.u, face.v].map(|axis| {
                // How many pixels one voxel along this axis covers.
                let pixels = frame.camera.right[axis].hypot(frame.camera.up[axis]) * frame.scale;
                (frame.grid && pixels >= SMALLEST_GRID).then_some(pixels)
            }),
        };
        for triangle in split(quad) {
            let corners = triangle.map(|i| &corners[i]);
            fill(image, &mut nearness, corners, &paint);
        }
    }
}

/// Cut a rectangle along the diagonal that bends its shading the least.
fn split(quad: &Quad) -> [[usize; 3]; 2] {
    let [a, b, c, d] = quad.light;
    if a + c >= b + d {
        [[0, 1, 2], [0, 2, 3]]
    } else {
        [[1, 2, 3], [1, 3, 0]]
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
