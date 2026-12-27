//! Named points for the game: in a rig, or as `NAME.points.json` beside a plain `NAME.vox`.

use serde_json::{Map, Value, json};

use super::VoxModel;
use crate::document::{Point, Position};
use crate::files::json_text;

/// A position in the exported model's own cells: `[0, 0, 0]` is the low corner of its first
/// cell.
pub fn position_in(model: &VoxModel, position: Position) -> Position {
    std::array::from_fn(|axis| position[axis] - f64::from(model.offset[axis]))
}

pub fn points_in(model: &VoxModel, points: &[Point]) -> Vec<Point> {
    let points = points.iter().map(|point| Point {
        name: point.name.clone(),
        position: position_in(model, point.position),
        turn: point.turn,
    });
    points.collect()
}

/// Whole numbers without `.0`, as somebody would type them.
pub fn numbers(position: Position) -> Value {
    json!(position.map(|n| match n.fract() {
        0.0 => json!(n as i64),
        _ => json!(n),
    }))
}

pub fn by_name(points: &[Point]) -> Map<String, Value> {
    let places = points.iter();
    places
        .map(|point| (point.name.clone(), numbers(point.position)))
        .collect()
}

/// The turns of the points that have one, in degrees.
pub fn turns(points: &[Point]) -> Map<String, Value> {
    let turned = points.iter().filter(|point| point.turn != 0);
    turned
        .map(|point| (point.name.clone(), json!(point.turn)))
        .collect()
}

/// `{"model": "pistol.vox", "size": [x, y, z], "points": {"grip": [x, y, z]}}`.
pub fn to_points_file(points: &[Point], model: &VoxModel, name: &str) -> String {
    let mut file = json!({"model": name, "size": model.size, "points": by_name(points)});
    let turns = turns(points);
    if !turns.is_empty() {
        file["turns"] = Value::Object(turns);
    }
    json_text(&file)
}
