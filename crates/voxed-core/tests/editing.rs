//! Operations, batches and undo.

mod common;

use common::{editor, everything, model, operations};
use serde_json::json;
use voxed_core::error::Kind;
use voxed_core::shapes::Geometry;

#[test]
fn one_edit_makes_a_barrel_longer() {
    let mut editor = model(
        json!([{"op": "add_shape", "id": "barrel", "kind": "cylinder",
        "axis": "y", "color": "gunmetal", "at": [0, 0, 0], "size": [3, 10, 3]}]),
    );
    let longer = json!([{"op": "edit_shape", "id": "barrel", "size": [3, 12, 3]}]);
    editor.apply(&operations(longer)).unwrap();
    let Geometry::Cylinder { block, axis } = &editor.project().shape("barrel").unwrap().geometry
    else {
        panic!("still a cylinder");
    };
    assert_eq!((block.size, axis.index()), ([3, 12, 3], 1));
}

#[test]
fn a_batch_applies_whole_or_not_at_all_and_undoes_as_one() {
    let mut editor = everything();
    let before = editor.project().clone();
    let bad = operations(json!([
        {"op": "remove_shape", "id": "ball"},
        {"op": "edit_shape", "id": "missing", "color": "rust"}
    ]));
    let error = editor.apply(&bad).unwrap_err();
    assert_eq!(error.kind, Kind::NotFound);
    assert!(
        error.message.contains("operation 2 of 2 (edit_shape)"),
        "{error}"
    );
    assert!(error.message.contains("base, hole"), "{error}");
    assert_eq!(*editor.project(), before);

    let good = operations(json!([
        {"op": "remove_shape", "id": "ball"},
        {"op": "edit_shape", "id": "base", "new_id": "floor", "move_by": [1, 0, 0]}
    ]));
    assert_eq!(editor.apply(&good).unwrap(), ["floor"]);
    let after = editor.project().clone();
    let after_voxels = editor.built().clone();
    editor.undo(1).unwrap();
    assert_eq!(*editor.project(), before);
    editor.redo(5).unwrap();
    assert_eq!(*editor.project(), after);
    assert_eq!(*editor.built(), after_voxels);
}

#[test]
fn history_ends_and_a_new_change_forgets_what_was_undone() {
    let mut editor = everything();
    assert_eq!(editor.undo(99).unwrap().len(), 1);
    assert_eq!(editor.undo(1).unwrap_err().kind, Kind::Conflict);
    let paint = json!([{"op": "paint_voxels", "color": "rust", "cells": [[0, 0, 0]]}]);
    editor.apply(&operations(paint)).unwrap();
    assert_eq!(editor.redo(1).unwrap_err().kind, Kind::Conflict);
}

#[test]
fn strokes_join_until_something_else_happens() {
    let mut editor = editor();
    for step in [
        json!({"op": "paint_voxels", "color": "rust", "cells": [[0, 0, 0], [1, 0, 0]]}),
        json!({"op": "paint_voxels", "color": "rust", "cells": [[1, 0, 0], [2, 0, 0]]}),
        json!({"op": "erase_voxels", "cells": [[0, 0, 0]]}),
        json!({"op": "paint_voxels", "color": "rust", "cells": [[5, 0, 0]]}),
    ] {
        editor.apply(&operations(json!([step]))).unwrap();
    }
    assert_eq!(editor.project().shapes().count(), 3);
    assert_eq!(editor.built().grid.count(), 3);
}

#[test]
fn changing_kind_or_mode_drops_only_what_no_longer_fits() {
    let mut editor = everything();
    let apply = json!([
        {"op": "edit_shape", "id": "spike", "kind": "box"},
        {"op": "edit_shape", "id": "ball", "mode": "cut"}
    ]);
    editor.apply(&operations(apply)).unwrap();
    assert!(editor.project().shape("ball").unwrap().color.is_none());
    // Back again it needs a colour, and says so.
    let back = operations(json!([{"op": "edit_shape", "id": "ball", "mode": "add"}]));
    let error = editor.apply(&back).unwrap_err();
    assert!(error.message.contains("color is missing"), "{error}");
}

#[test]
fn shapes_follow_their_colours() {
    let mut editor = everything();
    let rename =
        json!([{"op": "edit_color", "name": "rust", "new_name": "old rust", "color": "#112233"}]);
    editor.apply(&operations(rename)).unwrap();
    let ball = editor.project().shape("ball").unwrap();
    assert_eq!(ball.color.as_deref(), Some("old rust"));

    let lose = json!([{"op": "set_palette", "replace": true, "colors": [{"name": "a", "color": "#000000"}]}]);
    let error = editor.apply(&operations(lose)).unwrap_err();
    assert!(
        error.message.contains("\"old rust\" (shape \"ball\")"),
        "{error}"
    );

    let taken = json!([{"op": "edit_color", "name": "bone", "new_name": "skin"}]);
    assert_eq!(
        editor.apply(&operations(taken)).unwrap_err().kind,
        Kind::Conflict
    );
}

#[test]
fn reordering_by_neighbour() {
    let order = |editor: &voxed_core::editor::Editor| -> Vec<String> {
        editor
            .project()
            .shapes()
            .map(|shape| shape.id.clone())
            .collect()
    };
    let mut editor = everything();
    let last = order(&editor).pop().unwrap();
    for (step, place) in [
        (
            json!({"op": "reorder_shape", "id": last, "before": "base"}),
            0,
        ),
        (
            json!({"op": "reorder_shape", "id": last, "after": "hole"}),
            2,
        ),
        (
            json!({"op": "reorder_shape", "id": last, "before": "ramp"}),
            4,
        ),
        (json!({"op": "reorder_shape", "id": last, "position": 7}), 7),
    ] {
        editor.apply(&operations(json!([step]))).unwrap();
        assert_eq!(order(&editor)[place], last);
    }
    for bad in [
        json!({"op": "reorder_shape", "id": "base"}),
        json!({"op": "reorder_shape", "id": "base", "position": 8}),
        json!({"op": "reorder_shape", "id": "base", "position": 1, "after": "hole"}),
        json!({"op": "reorder_shape", "id": "base", "after": "base"}),
    ] {
        assert!(editor.apply(&operations(json!([bad]))).is_err());
    }
}

#[test]
fn points_are_set_moved_removed_and_undone() {
    let mut editor = everything();
    let set = |name: &str, at: [f64; 3]| json!([{"op": "set_point", "name": name, "position": at}]);
    editor
        .apply(&operations(set("grip", [1.5, 2.0, -3.0])))
        .unwrap();
    editor
        .apply(&operations(set("grip", [1.0, 2.0, 3.0])))
        .unwrap();
    assert_eq!(editor.project().points.len(), 1);
    assert!(
        editor
            .apply(&operations(set("grip", [0.25, 0.0, 0.0])))
            .is_err()
    );
    assert!(
        editor
            .apply(&operations(set("grip", [1e9, 0.0, 0.0])))
            .is_err()
    );
    editor.undo(1).unwrap();
    assert_eq!(editor.project().points[0].position, [1.5, 2.0, -3.0]);
    let missing = operations(json!([{"op": "remove_point", "name": "muzzle"}]));
    assert!(editor.apply(&missing).unwrap_err().message.contains("grip"));
    editor
        .apply(&operations(json!([{"op": "remove_point", "name": "grip"}])))
        .unwrap();
    assert!(editor.project().points.is_empty());
}

#[test]
fn wrong_values_name_their_field() {
    use voxed_core::operations::Operation;
    let error = |value| Operation::read_all(vec![value]).unwrap_err().message;
    for (value, expected) in [
        (
            json!({"op": "add_shape", "kind": "box", "at": [0, 0, 0], "size": [1, 1]}),
            "`size`: invalid length 2",
        ),
        (
            json!({"op": "add_shape", "kind": "voxels", "cells": [[0, 0, 0], [1, 2]]}),
            "`cells[1]`",
        ),
        (
            json!({"op": "edit_shape", "id": "a", "mirror": {"x": "left"}}),
            "`mirror.x`",
        ),
        (
            json!({"op": "edit_shape", "id": "a", "at": [0, 0.5, 0]}),
            "`at[1]`",
        ),
        (
            json!({"op": "add_shape", "kind": "line", "thickness": "fat"}),
            "`thickness`",
        ),
        (
            json!({"op": "set_palette", "colors": [{"name": "a", "color": "red"}]}),
            "`colors[0].color`",
        ),
        (json!({"op": "explode"}), "add_shape"),
        (json!(7), "add_shape"),
    ] {
        let message = error(value);
        assert!(message.contains(expected), "{message}");
        assert!(message.contains("operation 1 of 1"), "{message}");
    }
}
