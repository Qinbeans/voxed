//! Operations, batches and undo.

mod common;

use common::{editor, everything, model, operations};
use serde_json::json;
use voxed_core::document::Difference;
use voxed_core::editor::{Author, Editor};
use voxed_core::error::Kind;
use voxed_core::operations::Operation;
use voxed_core::shapes::Geometry;

#[test]
fn one_edit_makes_a_barrel_longer() {
    let mut editor = model(
        json!([{"op": "add_shape", "id": "barrel", "kind": "cylinder",
        "axis": "y", "color": "gunmetal", "at": [0, 0, 0], "size": [3, 10, 3]}]),
    );
    let longer = json!([{"op": "edit_shape", "id": "barrel", "size": [3, 12, 3]}]);
    editor.apply(Author::Person, &operations(longer)).unwrap();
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
    let error = editor.apply(Author::Person, &bad).unwrap_err();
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
    assert_eq!(editor.apply(Author::Person, &good).unwrap().ids, ["floor"]);
    let after = editor.project().clone();
    let after_voxels = editor.built().clone();
    editor.undo(Author::Person, 1).unwrap();
    assert_eq!(*editor.project(), before);
    editor.redo(Author::Person, 5).unwrap();
    assert_eq!(*editor.project(), after);
    assert_eq!(*editor.built(), after_voxels);
}

#[test]
fn history_ends_and_a_new_change_forgets_what_was_undone() {
    let mut editor = everything();
    assert_eq!(editor.undo(Author::Person, 99).unwrap().len(), 1);
    assert_eq!(
        editor.undo(Author::Person, 1).unwrap_err().kind,
        Kind::Conflict
    );
    let paint = json!([{"op": "paint_voxels", "color": "rust", "cells": [[0, 0, 0]]}]);
    editor.apply(Author::Person, &operations(paint)).unwrap();
    assert_eq!(
        editor.redo(Author::Person, 1).unwrap_err().kind,
        Kind::Conflict
    );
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
        editor
            .apply(Author::Person, &operations(json!([step])))
            .unwrap();
    }
    assert_eq!(editor.project().shapes().count(), 3);
    assert_eq!(editor.built().parts[0].grid.count(), 3);
}

#[test]
fn changing_kind_or_mode_drops_only_what_no_longer_fits() {
    let mut editor = everything();
    let apply = json!([
        {"op": "edit_shape", "id": "spike", "kind": "box"},
        {"op": "edit_shape", "id": "ball", "mode": "cut"}
    ]);
    editor.apply(Author::Person, &operations(apply)).unwrap();
    assert!(editor.project().shape("ball").unwrap().color.is_none());
    // Back again it needs a colour, and says so.
    let back = operations(json!([{"op": "edit_shape", "id": "ball", "mode": "add"}]));
    let error = editor.apply(Author::Person, &back).unwrap_err();
    assert!(error.message.contains("color is missing"), "{error}");
}

#[test]
fn shapes_follow_their_colours() {
    let mut editor = everything();
    let rename =
        json!([{"op": "edit_color", "name": "rust", "new_name": "old rust", "color": "#112233"}]);
    editor.apply(Author::Person, &operations(rename)).unwrap();
    let ball = editor.project().shape("ball").unwrap();
    assert_eq!(ball.color.as_deref(), Some("old rust"));

    let lose = json!([{"op": "set_palette", "replace": true, "colors": [{"name": "a", "color": "#000000"}]}]);
    let error = editor.apply(Author::Person, &operations(lose)).unwrap_err();
    assert!(
        error.message.contains("\"old rust\" (shape \"ball\")"),
        "{error}"
    );

    let taken = json!([{"op": "edit_color", "name": "bone", "new_name": "skin"}]);
    assert_eq!(
        editor
            .apply(Author::Person, &operations(taken))
            .unwrap_err()
            .kind,
        Kind::Conflict
    );
}

#[test]
fn reordering_by_neighbour() {
    let order = |editor: &Editor| -> Vec<String> {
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
        editor
            .apply(Author::Person, &operations(json!([step])))
            .unwrap();
        assert_eq!(order(&editor)[place], last);
    }
    for bad in [
        json!({"op": "reorder_shape", "id": "base"}),
        json!({"op": "reorder_shape", "id": "base", "position": 8}),
        json!({"op": "reorder_shape", "id": "base", "position": 1, "after": "hole"}),
        json!({"op": "reorder_shape", "id": "base", "after": "base"}),
    ] {
        assert!(
            editor
                .apply(Author::Person, &operations(json!([bad])))
                .is_err()
        );
    }
}

#[test]
fn points_are_set_moved_removed_and_undone() {
    let mut editor = everything();
    let set = |name: &str, at: [f64; 3]| json!([{"op": "set_point", "name": name, "position": at}]);
    editor
        .apply(Author::Person, &operations(set("grip", [1.5, 2.0, -3.0])))
        .unwrap();
    editor
        .apply(Author::Person, &operations(set("grip", [1.0, 2.0, 3.0])))
        .unwrap();
    assert_eq!(editor.project().parts[0].points.len(), 1);
    assert!(
        editor
            .apply(Author::Person, &operations(set("grip", [0.25, 0.0, 0.0])))
            .is_err()
    );
    assert!(
        editor
            .apply(Author::Person, &operations(set("grip", [1e9, 0.0, 0.0])))
            .is_err()
    );
    editor.undo(Author::Person, 1).unwrap();
    assert_eq!(
        editor.project().parts[0].points[0].position,
        [1.5, 2.0, -3.0]
    );
    let missing = operations(json!([{"op": "remove_point", "name": "muzzle"}]));
    assert!(
        editor
            .apply(Author::Person, &missing)
            .unwrap_err()
            .message
            .contains("grip")
    );
    editor
        .apply(
            Author::Person,
            &operations(json!([{"op": "remove_point", "name": "grip"}])),
        )
        .unwrap();
    assert!(editor.project().parts[0].points.is_empty());
}

#[test]
fn wrong_values_name_their_field() {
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

#[test]
fn growing_moves_one_side_only() {
    let mut editor = model(
        json!([{"op": "add_shape", "id": "a", "kind": "box", "color": "rust",
        "at": [0, 0, 0], "size": [4, 4, 4]}]),
    );
    for (side, by, min, max) in [
        ("+y", 2, [0, 0, 0], [4, 6, 4]),
        ("-x", 3, [-3, 0, 0], [4, 6, 4]),
        ("-x", -5, [2, 0, 0], [4, 6, 4]),
    ] {
        let grow = json!([{"op": "edit_shape", "id": "a", "grow": {"side": side, "by": by}}]);
        editor.apply(Author::Person, &operations(grow)).unwrap();
        let bounds = editor.project().shape("a").unwrap().bounds();
        assert_eq!((bounds.min, bounds.max), (min, max));
    }
    let vanish = json!([{"op": "edit_shape", "id": "a", "grow": {"side": "+z", "by": -4}}]);
    assert!(editor.apply(Author::Person, &operations(vanish)).is_err());
    let mut line = model(
        json!([{"op": "add_shape", "id": "a", "kind": "line", "color": "rust",
        "from": [0, 0, 0], "to": [4, 4, 4]}]),
    );
    let grow = json!([{"op": "edit_shape", "id": "a", "grow": {"side": "+z", "by": 1}}]);
    assert!(
        line.apply(Author::Person, &operations(grow))
            .unwrap_err()
            .message
            .contains("thickness")
    );
}

#[test]
fn a_drag_is_one_step_and_can_be_called_off() {
    let mut editor = everything();
    let before = editor.project().clone();
    let steps = editor.undo_steps();
    let drag =
        |by: i32| operations(json!([{"op": "edit_shape", "id": "ball", "move_by": [by, 0, 0]}]));
    for by in 1..5 {
        editor.try_out(&drag(by)).unwrap();
        assert_eq!(editor.undo_steps(), steps);
    }
    let moved = editor.shown().project.shape("ball").unwrap().bounds();
    assert_eq!(
        moved.min[0],
        before.shape("ball").unwrap().bounds().min[0] + 4,
        "not 1+2+3+4"
    );
    editor.finish_trial(false);
    assert_eq!(*editor.project(), before);

    editor.try_out(&drag(3)).unwrap();
    assert!(editor.try_out(&drag(100_000)).is_err());
    editor.finish_trial(true);
    assert_eq!(editor.undo_steps(), steps + 1);
    editor.undo(Author::Person, 1).unwrap();
    assert_eq!(*editor.project(), before);

    // Back where it began, there is nothing to remember.
    editor.try_out(&drag(0)).unwrap();
    editor.finish_trial(true);
    assert_eq!(editor.undo_steps(), steps);
}

#[test]
fn picking_finds_the_shape_one_sees() {
    use voxed_core::voxels::shape_at;
    let editor = everything();
    let picked = |cell| shape_at(editor.project(), cell).map(|shape| shape.id.as_str());
    assert_eq!(picked([0, 3, 5]), Some("base"));
    assert_eq!(picked([0, 3, 6]), Some("stripe"));
    assert_eq!(picked([-3, 2, 5]), Some("voxels-1"));
    assert_eq!(picked([4, 7, 5]), None, "cut away");
    assert_eq!(picked([500, 0, 0]), None);
}

fn move_x(id: &str, by: i32) -> Vec<Operation> {
    operations(json!([{ "op": "edit_shape", "id": id, "move_by": [by, 0, 0] }]))
}

fn place(editor: &Editor, id: &str) -> i32 {
    editor.project().shape(id).unwrap().geometry.bounds().min[0]
}

#[test]
fn a_drag_goes_on_while_an_agent_edits() {
    let mut editor = everything();
    let start = place(&editor, "base");
    editor.try_out(&move_x("base", 5)).unwrap();
    // The agent works on the project without the unfinished drag, also on the same shape.
    let grow = json!([{ "op": "edit_shape", "id": "base", "grow": { "side": "+z", "by": 1 } }]);
    editor.apply(Author::Agent, &operations(grow)).unwrap();
    assert_eq!(place(&editor, "base"), start);
    let shown = editor.shown().project.shape("base").unwrap();
    assert_eq!(shown.geometry.bounds().min[0], start + 5);

    editor.try_out(&move_x("base", 7)).unwrap();
    editor.finish_trial(true);
    assert_eq!(place(&editor, "base"), start + 7);
    // Two steps, in the order they were finished.
    assert_eq!(editor.undo(Author::Person, 1).unwrap(), ["drag"]);
    assert_eq!(place(&editor, "base"), start);
    assert_eq!(editor.undo(Author::Person, 1).unwrap(), ["edit_shape"]);
    assert_eq!(*editor.project(), *everything().project());
}

#[test]
fn a_drag_ends_when_its_shape_is_removed() {
    let mut editor = everything();
    editor.try_out(&move_x("stripe", 1)).unwrap();
    let remove = json!([{ "op": "remove_shape", "id": "stripe" }]);
    editor.apply(Author::Agent, &operations(remove)).unwrap();
    assert!(!editor.is_dragging());
    let steps = editor.undo_steps();
    assert!(editor.try_out(&move_x("stripe", 2)).is_err());
    editor.finish_trial(true);
    assert_eq!(editor.undo_steps(), steps);
}

#[test]
fn an_agent_takes_back_only_what_agents_did() {
    let mut editor = everything();
    editor.apply(Author::Person, &move_x("base", 1)).unwrap();
    editor.apply(Author::Agent, &move_x("base", 1)).unwrap();
    editor.apply(Author::Agent, &move_x("base", 1)).unwrap();
    // It stops at the person's step, and then says why.
    assert_eq!(editor.undo(Author::Agent, 9).unwrap().len(), 2);
    let refused = editor.undo(Author::Agent, 1).unwrap_err();
    assert!(refused.message.contains("person"), "{refused}");
    // What it undid itself it may bring back, but not what the person undid.
    editor.redo(Author::Agent, 2).unwrap();
    editor.undo(Author::Person, 1).unwrap();
    assert!(editor.redo(Author::Agent, 1).is_err());
    editor.redo(Author::Person, 1).unwrap();
    // It is still the agent's change, whoever brought it back.
    editor.undo(Author::Agent, 1).unwrap();
}

#[test]
fn differences_name_what_changed() {
    let mut editor = everything();
    let before = editor.project().clone();
    let batch = json!([
        { "op": "edit_shape", "id": "base", "move_by": [1, 0, 0] },
        { "op": "add_shape", "id": "new", "kind": "box", "color": "steel", "at": [0, 0, 0], "size": [1, 1, 1] },
        { "op": "remove_shape", "id": "stripe" },
        { "op": "set_point", "name": "grip", "position": [0, 0, 0] }
    ]);
    editor.apply(Author::Agent, &operations(batch)).unwrap();
    let difference = Difference::between(&before, editor.project());
    assert_eq!(
        difference.describe(),
        "added new; changed base; removed stripe; changed the points"
    );
    let before = editor.project().clone();
    let rename = json!([{ "op": "edit_shape", "id": "base", "new_id": "body" }]);
    editor.apply(Author::Agent, &operations(rename)).unwrap();
    let difference = Difference::between(&before, editor.project());
    assert_eq!(difference.describe(), "renamed base to body");
    assert!(Difference::between(editor.project(), editor.project()).is_empty());
}
