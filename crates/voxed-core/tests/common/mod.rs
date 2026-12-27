//! Shared by the tests.

use serde_json::{Value, json};
use voxed_core::document::Project;
use voxed_core::editor::{Author, Editor};
use voxed_core::operations::Operation;

pub fn editor() -> Editor {
    Editor::new(Project::new("test").unwrap()).unwrap()
}

/// Operations as an agent writes them.
pub fn operations(value: Value) -> Vec<Operation> {
    let Value::Array(values) = value else {
        panic!("a list of operations");
    };
    Operation::read_all(values).unwrap()
}

pub fn model(value: Value) -> Editor {
    let mut editor = editor();
    editor.apply(Author::Person, &operations(value)).unwrap();
    editor
}

/// Every kind of shape and mode, lopsided on every axis.
#[allow(dead_code)]
pub fn everything() -> Editor {
    model(json!([
        {"op": "add_shape", "id": "base", "kind": "box", "color": "concrete", "at": [-3, 2, 5], "size": [20, 14, 4]},
        {"op": "add_shape", "id": "hole", "kind": "cylinder", "mode": "cut", "at": [2, 5, 5], "size": [5, 5, 4]},
        {"op": "add_shape", "id": "ball", "kind": "sphere", "color": "rust", "at": [-3, 2, 9], "size": [7, 7, 7]},
        {"op": "add_shape", "id": "spike", "kind": "cone", "color": "bone", "at": [10, 9, 9], "size": [6, 6, 9]},
        {"op": "add_shape", "id": "ramp", "kind": "wedge", "color": "hazard-yellow", "at": [6, 2, 9], "size": [8, 4, 5]},
        {"op": "add_shape", "id": "pipe", "kind": "line", "color": "steel", "from": [-2, 14, 9], "to": [8, 12, 17], "thickness": 2},
        {"op": "add_shape", "id": "stripe", "kind": "box", "mode": "recolor", "color": "blood-red", "at": [-3, 2, 6], "size": [20, 14, 1]},
        {"op": "paint_voxels", "color": "oil-black", "cells": [[-3, 2, 5], [16, 2, 5]]}
    ]))
}

/// A body with a stock that folds, and a handguard that carries a light. Nothing overlaps, and
/// the folded stock runs along the body's right side.
#[allow(dead_code)]
pub fn gun() -> Value {
    json!([
        {"op": "edit_part", "name": "main", "new_name": "body"},
        {"op": "add_shape", "id": "frame", "kind": "box", "color": "gunmetal", "at": [0, 0, 0], "size": [3, 12, 8]},
        {"op": "set_point", "name": "stock", "position": [2, 0, 4]},
        {"op": "set_point", "name": "front", "position": [2, 12, 5]},
        {"op": "set_point", "name": "muzzle", "position": [2, 24, 5.5]},
        {"op": "add_part", "name": "stock", "on": {"part": "body", "point": "stock"}, "joint": [3, 0, 4]},
        {"op": "add_shape", "part": "stock", "id": "arm", "kind": "box", "color": "steel", "at": [0, -10, 2], "size": [3, 10, 4]},
        {"op": "add_part", "name": "handguard", "on": {"part": "body", "point": "front"}},
        {"op": "add_shape", "part": "handguard", "id": "guard", "kind": "box", "color": "oil-black", "at": [1, 12, 3], "size": [1, 10, 4], "mirror": {"x": 2}},
        {"op": "set_point", "part": "handguard", "name": "rail", "position": [0, 14, 5]},
        {"op": "add_part", "name": "light", "on": {"part": "handguard", "point": "rail"}},
        {"op": "add_shape", "part": "light", "id": "lamp", "kind": "box", "color": "bone", "at": [-1, 14, 4], "size": [2, 4, 2]},
        {"op": "set_pose", "name": "folded", "parts": {"stock": {"turn": [0, 0, 180]}}}
    ])
}
