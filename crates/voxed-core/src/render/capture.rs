//! Whole pictures: one view, or a sheet of four.

use serde::Serialize;

use super::labels::{self, GLYPH};
use super::raster::{Frame, draw};
use super::{Camera, Image, View};
use crate::config::limits::{IMAGE_SIZE, ZOOM};
use crate::document::{Palette, Position};
use crate::error::{Error, Result};
use crate::mesh::Mesh;
use crate::posing::Placement;
use crate::voxels::Bounds;

/// Neutral, and lighter than oily black so that dark models stand out.
const BACKGROUND: [u8; 3] = [98, 104, 116];
/// Each side is drawn this many times larger and then averaged down.
const SMOOTHING: u32 = 2;
/// How much of a panel the model may fill.
const FILL: f64 = 0.80;

const SHEET: [View; 4] = [View::Front, View::Right, View::Top, View::ThreeQuarter];

/// What to look from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Angle {
    /// Front, right side, top and three-quarter, all at the same scale.
    Sheet,
    View(View),
    /// Degrees, as for [`Camera::new`].
    Free {
        yaw: f64,
        pitch: f64,
    },
}

#[derive(Clone, Debug)]
pub struct PictureOptions {
    pub angle: Angle,
    /// 1 fits the model.
    pub zoom: f64,
    /// The project coordinate in the middle of the picture; the model's middle if not given.
    pub look_at: Option<[f64; 3]>,
    /// Side of the square picture, in pixels.
    pub size: u32,
    /// Draw the edges between voxels, where there is room.
    pub grid: bool,
    /// Mark the project's named points.
    pub points: bool,
}

impl Default for PictureOptions {
    fn default() -> Self {
        Self {
            angle: Angle::Sheet,
            zoom: 1.0,
            look_at: None,
            size: 1024,
            grid: false,
            points: false,
        }
    }
}

/// What there is to see.
pub struct Scene<'a> {
    pub palette: &'a Palette,
    pub meshes: Vec<(&'a Mesh, Placement)>,
    /// Names, and where they are.
    pub points: Vec<(String, Position)>,
}

impl Scene<'_> {
    /// The box around everything but the points, or `None` without a voxel.
    fn bounds(&self) -> Option<Bounds> {
        Bounds::around(self.meshes.iter().flat_map(|(mesh, placement)| {
            let corners = mesh.quads.iter().flat_map(|quad| quad.corners);
            corners.map(|corner| placement.position(corner.map(f64::from)))
        }))
    }
}

pub struct Picture {
    pub image: Image,
    /// Left to right, then top to bottom.
    pub panels: Vec<Panel>,
}

/// What one panel shows, for measuring on it.
#[derive(Clone, Debug, Serialize)]
pub struct Panel {
    pub title: String,
    pub pixels_per_voxel: f64,
}

pub fn picture(scene: &Scene, options: &PictureOptions) -> Result<Picture> {
    check(options)?;
    let points = if options.points {
        &scene.points[..]
    } else {
        &[]
    };
    let Some(bounds) = scene.bounds() else {
        return Err(Error::conflict(
            "there are no voxels here, so there is nothing to see: add a shape first",
        ));
    };
    let views: Vec<(String, Option<View>, Camera)> = match options.angle {
        Angle::Sheet => SHEET.map(named).into(),
        Angle::View(view) => vec![named(view)],
        Angle::Free { yaw, pitch } => vec![(
            format!("YAW {yaw} PITCH {pitch}"),
            None,
            Camera::new(yaw, pitch),
        )],
    };
    let seen = points.iter().fold(bounds, |seen, (_, position)| {
        seen.union(Bounds::of_cell(position.map(|n| n.floor() as i32)))
    });
    let across = if views.len() > 1 { 2 } else { 1 };
    let side = options.size / across;
    let fit = views
        .iter()
        .map(|(_, _, camera)| fitting_scale(camera, &seen, f64::from(side)))
        .fold(f64::INFINITY, f64::min);
    let scale = fit * options.zoom;

    let text_scale = if side >= 480 { 2 } else { 1 };
    let mut image = Image::new(options.size, options.size, BACKGROUND);
    let mut panels = Vec::new();
    for (index, (title, view, camera)) in views.into_iter().enumerate() {
        let large = side * SMOOTHING;
        let mut panel = Image::new(large, large, BACKGROUND);
        let frame = Frame {
            camera: &camera,
            center: options.look_at.unwrap_or(seen.middle()),
            scale: scale * f64::from(SMOOTHING),
            grid: options.grid,
        };
        draw(&mut panel, &scene.meshes, scene.palette, &frame);
        let mut panel = panel.shrunk(SMOOTHING);
        for (name, position) in points {
            let [x, y] = frame.place(*position, large);
            let at = [x, y].map(|n| (n / f64::from(SMOOTHING)) as i32);
            labels::point(&mut panel, at, text_scale, name);
        }
        labels::axes(&mut panel, &camera, text_scale);
        let margin = GLYPH * text_scale / 2;
        labels::text(&mut panel, margin, margin, text_scale, &title);
        if let Some(ranges) = view.and_then(|view| ranges(view, &bounds)) {
            let below = margin + (GLYPH + 3) * text_scale;
            labels::text(&mut panel, margin, below, text_scale, &ranges);
        }
        let (column, row) = (index as u32 % across, index as u32 / across);
        image.paste(&panel, column * side, row * side);
        panels.push(Panel {
            title,
            pixels_per_voxel: (scale * 100.0).round() / 100.0,
        });
    }
    if across == 2 {
        for step in 0..options.size as i32 {
            image.set(side as i32, step, [60, 64, 72]);
            image.set(step, side as i32, [60, 64, 72]);
        }
    }
    Ok(Picture { image, panels })
}

fn check(options: &PictureOptions) -> Result<()> {
    if !IMAGE_SIZE.contains(&options.size) {
        return Err(Error::invalid(format!(
            "size {} is not allowed: a picture's side is {} to {} pixels",
            options.size,
            IMAGE_SIZE.start(),
            IMAGE_SIZE.end()
        )));
    }
    if !ZOOM.contains(&options.zoom) {
        return Err(Error::invalid(format!(
            "zoom {} is not allowed: use {} to {}, where 1 fits the whole model",
            options.zoom,
            ZOOM.start(),
            ZOOM.end()
        )));
    }
    if let Angle::Free { yaw, pitch } = options.angle
        && !(yaw.abs() <= 360.0 && pitch.abs() <= 90.0)
    {
        return Err(Error::invalid(format!(
            "yaw {yaw}, pitch {pitch} is not allowed: use degrees, yaw -360 to 360 (0 front, \
             90 right side) and pitch -90 to 90 (90 straight down)"
        )));
    }
    Ok(())
}

fn named(view: View) -> (String, Option<View>, Camera) {
    (view.title().to_owned(), Some(view), view.camera())
}

/// Pixels to a voxel at which the whole model just fits.
fn fitting_scale(camera: &Camera, bounds: &Bounds, side: f64) -> f64 {
    let size = bounds.size().map(f64::from);
    let extent = |axis: [f64; 3]| -> f64 { (0..3).map(|i| axis[i].abs() * size[i]).sum() };
    side * FILL / extent(camera.right).max(extent(camera.up))
}

/// The coordinates a straight view covers, such as `X 0..16  Z 0..12`.
fn ranges(view: View, bounds: &Bounds) -> Option<String> {
    let axes = match view {
        View::Front | View::Back => [0, 2],
        View::Right | View::Left => [1, 2],
        View::Top | View::Bottom => [0, 1],
        View::ThreeQuarter => return None,
    };
    let shown = axes.map(|axis| {
        let name = ["X", "Y", "Z"][axis];
        format!("{name} {}..{}", bounds.min[axis], bounds.max[axis])
    });
    Some(shown.join("  "))
}
