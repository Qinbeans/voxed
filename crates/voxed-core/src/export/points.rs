//! Named points for the game, as `NAME.points.json` beside `NAME.vox`.

use serde_json::{Map, Value, json};

use super::VoxFile;
use crate::document::{Point, Position};
use crate::files::json_text;

/// Points in the exported file's own cells: `[0, 0, 0]` is the low corner of its first cell.
pub fn in_file(points: &[Point], vox: &VoxFile) -> Vec<Point> {
    let moved = |position: Position| {
        std::array::from_fn(|axis| position[axis] - f64::from(vox.offset[axis]))
    };
    let points = points.iter().map(|point| Point {
        name: point.name.clone(),
        position: moved(point.position),
    });
    points.collect()
}

/// `{"model": "pistol.vox", "size": [x, y, z], "points": {"grip": [x, y, z]}}`.
pub fn to_points_file(points: &[Point], vox: &VoxFile, model: &str) -> String {
    let places = points.iter().map(|point| {
        let position = point.position.map(|n| match n.fract() {
            0.0 => json!(n as i64),
            _ => json!(n),
        });
        (point.name.clone(), json!(position))
    });
    let places: Map<String, Value> = places.collect();
    json_text(&json!({"model": model, "size": vox.size, "points": places}))
}
