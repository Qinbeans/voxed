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

    /// The points to mark.
    fn marked(&self, options: &PictureOptions) -> &[(String, Position)] {
        if options.points { &self.points } else { &[] }
    }

    /// The model and the points that are marked.
    fn seen(&self, options: &PictureOptions, bounds: Bounds) -> Bounds {
        let points = self.marked(options).iter();
        points.fold(bounds, |seen, (_, position)| {
            seen.union(Bounds::of_cell(position.map(|n| n.floor() as i32)))
        })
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

impl Panel {
    fn new(title: String, scale: f64) -> Self {
        Self {
            title,
            pixels_per_voxel: (scale * 100.0).round() / 100.0,
        }
    }
}

pub fn picture(scene: &Scene, options: &PictureOptions) -> Result<Picture> {
    check(options)?;
    let bounds = scene.bounds().ok_or_else(nothing)?;
    let seen = scene.seen(options, bounds);
    let views: Vec<(String, Option<View>, Camera)> = match options.angle {
        Angle::Sheet => SHEET.map(named).into(),
        angle => vec![only(angle)],
    };
    let across = if views.len() > 1 { 2 } else { 1 };
    let side = options.size / across;
    let fit = views
        .iter()
        .map(|(_, _, camera)| fitting_scale(camera, &seen, f64::from(side)))
        .fold(f64::INFINITY, f64::min);
    let scale = fit * options.zoom;
    let center = options.look_at.unwrap_or(seen.middle());

    let mut image = Image::new(options.size, options.size, BACKGROUND);
    let mut panels = Vec::new();
    for (index, (title, view, camera)) in views.into_iter().enumerate() {
        let ranges = view.and_then(|view| ranges(view, &bounds));
        let lines = [title.as_str(), ranges.as_deref().unwrap_or_default()];
        let panel = panel(scene, options, &camera, center, scale, [side, side], lines);
        let (column, row) = (index as u32 % across, index as u32 / across);
        image.paste(&panel, column * side, row * side);
        panels.push(Panel::new(title, scale));
    }
    if across == 2 {
        rule(&mut image, [side, side]);
    }
    Ok(Picture { image, panels })
}

/// Most panels beside each other in a strip.
const ACROSS: u32 = 4;

/// The same view of several moments, each with a title and another line, at one scale and in one
/// place, so that what moves in the picture moves in the model. Its height is what it needs.
pub fn strip(moments: &[(String, String, Scene)], options: &PictureOptions) -> Result<Picture> {
    check(options)?;
    let seen = moments.iter().filter_map(|(_, _, scene)| {
        let bounds = scene.bounds()?;
        Some(scene.seen(options, bounds))
    });
    let seen = seen.reduce(Bounds::union).ok_or_else(nothing)?;
    let (_, _, camera) = only(options.angle);
    let across = (moments.len() as u32).min(ACROSS);
    let side = options.size / across;
    let scale = fitting_scale(&camera, &seen, f64::from(side)) * options.zoom;
    let center = options.look_at.unwrap_or(seen.middle());
    // Room for the two lines above, and for the axes.
    let lines = 5 * GLYPH * text_scale(side);
    let needed = extent(camera.up, &seen) * scale + 2.0 * f64::from(lines);
    let height = (needed as u32).min(side);

    let rows = (moments.len() as u32).div_ceil(across);
    let mut image = Image::new(side * across, height * rows, BACKGROUND);
    let mut panels = Vec::new();
    for (index, (title, below, scene)) in moments.iter().enumerate() {
        let lines = [title.as_str(), below];
        let panel = panel(
            scene,
            options,
            &camera,
            center,
            scale,
            [side, height],
            lines,
        );
        let (column, row) = (index as u32 % across, index as u32 / across);
        image.paste(&panel, column * side, row * height);
        panels.push(Panel::new(title.clone(), scale));
    }
    rule(&mut image, [side, height]);
    Ok(Picture { image, panels })
}

/// One view with its text. It is drawn as wide as high, and then cut to `height`.
fn panel(
    scene: &Scene,
    options: &PictureOptions,
    camera: &Camera,
    center: [f64; 3],
    scale: f64,
    [side, height]: [u32; 2],
    lines: [&str; 2],
) -> Image {
    let large = side * SMOOTHING;
    let mut drawn = Image::new(large, large, BACKGROUND);
    let frame = Frame {
        camera,
        center,
        scale: scale * f64::from(SMOOTHING),
        grid: options.grid,
    };
    draw(&mut drawn, &scene.meshes, scene.palette, &frame);
    let mut panel = drawn.shrunk(SMOOTHING);
    let text_scale = text_scale(side);
    for (name, position) in scene.marked(options) {
        let [x, y] = frame.place(*position, large);
        let at = [x, y].map(|n| (n / f64::from(SMOOTHING)) as i32);
        labels::point(&mut panel, at, text_scale, name);
    }
    if height < side {
        panel = panel.cropped(height);
    }
    labels::axes(&mut panel, camera, text_scale);
    let margin = GLYPH * text_scale / 2;
    for (number, line) in lines.into_iter().enumerate() {
        let top = margin + number as i32 * (GLYPH + 3) * text_scale;
        labels::text(&mut panel, margin, top, text_scale, line);
    }
    panel
}

fn text_scale(side: u32) -> i32 {
    if side >= 480 { 2 } else { 1 }
}

/// Lines between the panels.
fn rule(image: &mut Image, [width, height]: [u32; 2]) {
    const LINE: [u8; 3] = [60, 64, 72];
    for x in (width..image.width).step_by(width as usize) {
        (0..image.height as i32).for_each(|y| image.set(x as i32, y, LINE));
    }
    for y in (height..image.height).step_by(height as usize) {
        (0..image.width as i32).for_each(|x| image.set(x, y as i32, LINE));
    }
}

fn nothing() -> Error {
    Error::conflict("there are no voxels here, so there is nothing to see: add a shape first")
}

/// The one view of an angle; the front for a sheet.
fn only(angle: Angle) -> (String, Option<View>, Camera) {
    match angle {
        Angle::Sheet => named(SHEET[0]),
        Angle::View(view) => named(view),
        Angle::Free { yaw, pitch } => (
            format!("YAW {yaw} PITCH {pitch}"),
            None,
            Camera::new(yaw, pitch),
        ),
    }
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
    side * FILL / extent(camera.right, bounds).max(extent(camera.up, bounds))
}

/// How far a box reaches along a direction, in voxels.
fn extent(axis: [f64; 3], bounds: &Bounds) -> f64 {
    let size = bounds.size().map(f64::from);
    (0..3).map(|i| axis[i].abs() * size[i]).sum()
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
