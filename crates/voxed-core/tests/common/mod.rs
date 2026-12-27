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
