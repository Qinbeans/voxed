//! What shapes fill, and how they combine.

mod common;

use std::f64::consts::{FRAC_PI_4, FRAC_PI_6};

use common::{model, operations};
use serde_json::json;
use voxed_core::editor::{Author, Editor};
use voxed_core::error::Kind;

fn count(shape: serde_json::Value) -> usize {
    model(json!([shape])).built().parts[0].grid.count()
}

fn filled(editor: &Editor) -> Vec<[i32; 3]> {
    editor.built().parts[0]
        .grid
        .filled()
        .map(|(cell, _)| cell)
        .collect()
}

#[test]
fn a_box_fills_exactly_its_size() {
    let editor = model(json!([
        {"op": "add_shape", "kind": "box", "color": "rust", "at": [-2, 3, 4], "size": [2, 3, 5]}
    ]));
    let grid = &editor.built().parts[0].grid;
    assert_eq!(grid.count(), 30);
    let bounds = grid.filled_bounds().unwrap();
    assert_eq!((bounds.min, bounds.max), ([-2, 3, 4], [0, 6, 9]));
}

#[test]
fn round_shapes_touch_every_side_and_have_about_the_right_volume() {
    for size in [[8, 8, 8], [9, 5, 12], [1, 1, 1], [2, 2, 2], [20, 20, 20]] {
        for (kind, share) in [("sphere", FRAC_PI_6), ("cylinder", FRAC_PI_4)] {
            let editor = model(json!([
                {"op": "add_shape", "kind": kind, "color": "rust", "at": [0, 0, 0], "size": size}
            ]));
            let grid = &editor.built().parts[0].grid;
            assert_eq!(
                grid.filled_bounds().unwrap().size(),
                size,
                "{kind} {size:?}"
            );
            let volume = f64::from(size.iter().product::<i32>()) * share;
            if size[0] == 20 {
                assert!((grid.count() as f64 / volume - 1.0).abs() < 0.03, "{kind}");
            }
        }
    }
}

#[test]
fn a_cone_keeps_a_tip_and_points_where_told() {
    for (direction, axis, tip) in [("+z", 2, 7), ("-z", 2, 0), ("+x", 0, 7), ("-y", 1, 0)] {
        for side in [7, 8] {
            let mut size = [side; 3];
            size[axis] = 8;
            let editor = model(json!([{"op": "add_shape", "kind": "cone", "color": "bone",
                "at": [0, 0, 0], "size": size, "direction": direction}]));
            let layer = |n| {
                filled(&editor)
                    .iter()
                    .filter(|cell| cell[axis] == n)
                    .count()
            };
            assert!(
                (1..=4).contains(&layer(tip)),
                "{direction} tip {}",
                layer(tip)
            );
            assert!(layer(7 - tip) > 30, "{direction} base {}", layer(7 - tip));
        }
    }
}

#[test]
fn a_wedge_is_a_staircase_down_to_its_thin_side() {
    let editor = model(json!([
        {"op": "add_shape", "kind": "wedge", "color": "rust", "at": [0, 0, 0], "size": [4, 1, 4]}
    ]));
    let heights: Vec<usize> = (0..4)
        .map(|x| filled(&editor).iter().filter(|cell| cell[0] == x).count())
        .collect();
    assert_eq!(heights, [4, 3, 2, 1]);

    let hanging = model(json!([{"op": "add_shape", "kind": "wedge", "color": "rust",
        "at": [0, 0, 0], "size": [1, 4, 4], "direction": "-y", "flat": "+z"}]));
    assert!(filled(&hanging).contains(&[0, 0, 3]) && filled(&hanging).contains(&[0, 3, 0]));
    assert!(!filled(&hanging).contains(&[0, 0, 0]));
}

#[test]
fn lines_include_both_ends_and_have_no_gaps() {
    let editor = model(json!([
        {"op": "add_shape", "kind": "line", "color": "steel", "from": [0, 0, 0], "to": [9, -4, 6]}
    ]));
    let cells = filled(&editor);
    assert_eq!(cells.len(), 10);
    assert!(cells.contains(&[0, 0, 0]) && cells.contains(&[9, -4, 6]));
    for pair in cells.windows(2) {
        assert!(
            (0..3).all(|i| (pair[1][i] - pair[0][i]).abs() <= 1),
            "{pair:?}"
        );
    }
    assert_eq!(
        count(json!({"op": "add_shape", "kind": "line", "color": "steel",
            "from": [0, 0, 0], "to": [0, 0, 4], "thickness": 2})),
        2 * 2 * 6
    );
}

#[test]
fn shapes_apply_in_order_and_recolouring_never_fills() {
    let mut editor = model(json!([
        {"op": "add_shape", "id": "a", "kind": "box", "color": "rust", "at": [0, 0, 0], "size": [4, 1, 1]},
        {"op": "add_shape", "id": "b", "kind": "box", "mode": "cut", "at": [0, 0, 0], "size": [2, 1, 1]},
        {"op": "add_shape", "id": "c", "kind": "box", "mode": "recolour", "color": "bone", "at": [1, 0, 0], "size": [9, 1, 1]}
    ]));
    assert_eq!(filled(&editor), [[2, 0, 0], [3, 0, 0]]);
    assert_eq!(editor.built().parts[0].changed, [4, 2, 2]);
    let bone = editor.project().palette.index("bone").unwrap();
    assert!(
        editor.built().parts[0]
            .grid
            .filled()
            .all(|(_, color)| color == bone)
    );

    let moved = operations(json!([{"op": "reorder_shape", "id": "b", "position": 0}]));
    editor.apply(Author::Person, &moved).unwrap();
    assert_eq!(filled(&editor).len(), 4);
}

#[test]
fn mirroring_reflects_about_edges_and_cell_middles() {
    let cells = |mirror| {
        filled(&model(
            json!([{"op": "add_shape", "kind": "box", "color": "rust",
            "at": [0, 0, 0], "size": [2, 1, 1], "mirror": mirror}]),
        ))
    };
    assert_eq!(
        cells(json!({"x": 4})),
        [[0, 0, 0], [1, 0, 0], [6, 0, 0], [7, 0, 0]]
    );
    assert_eq!(
        cells(json!({"x": 2.5})),
        [[0, 0, 0], [1, 0, 0], [3, 0, 0], [4, 0, 0]]
    );
    assert_eq!(cells(json!({"x": 4, "y": 4, "z": 4})).len(), 16);
}

#[test]
fn sizes_that_would_exhaust_memory_are_refused() {
    let mut editor = common::editor();
    let mut refuse = |value| {
        let error = editor
            .apply(Author::Person, &operations(value))
            .unwrap_err();
        assert!(
            editor.project().shapes().next().is_none(),
            "nothing was kept"
        );
        error
    };
    let shape = |at: [i32; 3], size: [i32; 3]| json!({"op": "add_shape", "kind": "box", "color": "rust", "at": at, "size": size});
    for size in [
        [0, 1, 1],
        [-5, 1, 1],
        [256, 1, 1],
        [i32::MAX; 3],
        [i32::MIN; 3],
    ] {
        let error = refuse(json!([shape([0; 3], size)]));
        assert!(error.message.contains("1 to 255"), "{error}");
    }
    refuse(json!([shape([i32::MAX; 3], [1; 3])]));
    // Small shapes far apart make a large model.
    let error = refuse(json!([shape([0; 3], [1; 3]), shape([255, 0, 0], [1; 3])]));
    assert_eq!(error.kind, Kind::TooLarge);
    // Large shapes on top of each other take time instead.
    let error = refuse(json!(vec![shape([0; 3], [255; 3]); 7]));
    assert!(error.message.contains("cells between them"), "{error}");
    refuse(json!([{"op": "add_shape", "kind": "line", "color": "rust",
        "from": [0, 0, 0], "to": [1, 1, 1], "thickness": 33}]));
}

#[test]
fn errors_name_the_fields_a_kind_takes() {
    let error = serde_json::from_value::<voxed_core::shapes::Shape>(
        json!({"id": "a", "kind": "line", "color": "rust", "at": [0, 0, 0]}),
    );
    let message = error.unwrap_err().to_string();
    for part in ["from and to", "thickness", "not used by this kind: at"] {
        assert!(message.contains(part), "{message}");
    }
}

#[test]
fn a_box_section_makes_a_slanted_bar_with_flat_sides_and_ends() {
    // The pistol grip: 4 wide, 8 deep, leaning 5 back over 12 up.
    let editor = model(
        json!([{"op": "add_shape", "kind": "line", "section": "box", "color": "rust",
        "from": [2, 8, 12], "to": [2, 3, 0], "thickness": [4, 8]}]),
    );
    let cells = filled(&editor);
    assert_eq!(cells.len(), 4 * 8 * 13);
    for z in 0..=12 {
        let slice: Vec<_> = cells.iter().filter(|cell| cell[2] == z).collect();
        let side = |axis: usize| {
            let along = slice.iter().map(|cell| cell[axis]);
            (along.clone().min().unwrap(), along.max().unwrap())
        };
        assert_eq!((slice.len(), side(0)), (32, (1, 4)));
        assert_eq!(side(1).1 - side(1).0, 7);
    }
    // Along the other axes, width and height are the ones left over, in order.
    for (to, size) in [
        ([9, 0, 0], [10, 2, 3]),
        ([0, 9, 0], [2, 10, 3]),
        ([0, 0, 9], [2, 3, 10]),
    ] {
        let editor = model(json!([{"op": "add_shape", "kind": "line", "section": "box",
            "color": "rust", "from": [0, 0, 0], "to": to, "thickness": [2, 3]}]));
        assert_eq!(
            editor.built().parts[0].grid.filled_bounds().unwrap().size(),
            size
        );
        assert_eq!(
            editor.project().shapes().next().unwrap().bounds().size(),
            size
        );
    }
}

#[test]
fn a_round_line_takes_one_thickness() {
    let shape = |fields: serde_json::Value| {
        let mut line =
            json!({"id": "a", "kind": "line", "color": "rust", "from": [0, 0, 0], "to": [5, 0, 0]});
        line.as_object_mut()
            .unwrap()
            .extend(fields.as_object().unwrap().clone());
        serde_json::from_value::<voxed_core::shapes::Shape>(line)
    };
    let error = shape(json!({"thickness": [2, 3]})).unwrap_err().to_string();
    assert!(error.contains("one number for section"), "{error}");
    assert!(shape(json!({"thickness": 33})).is_err());
    assert!(shape(json!({"thickness": 33, "section": "box"})).is_ok());
    assert!(shape(json!({"thickness": [2, 256], "section": "box"})).is_err());
    let error = shape(json!({"thickness": [1, 2, 3]}))
        .unwrap_err()
        .to_string();
    assert!(error.contains("[width, height]"), "{error}");
}

#[test]
fn repeats_make_a_row_that_mirrors_whole() {
    let editor = model(
        json!([{"op": "add_shape", "kind": "box", "color": "rust", "at": [0, 0, 0],
        "size": [1, 1, 4], "repeat": {"count": 4, "step": [0, 2, 0]}, "mirror": {"x": 3}}]),
    );
    let cells = filled(&editor);
    assert_eq!(cells.len(), 4 * 4 * 2);
    let foot: Vec<_> = cells.iter().filter(|cell| cell[2] == 0).copied().collect();
    let expected = [0, 5].map(|x| [0, 2, 4, 6].map(|y| [x, y, 0]));
    assert_eq!(foot, expected.concat());
    let bounds = editor.project().shapes().next().unwrap().bounds();
    assert_eq!((bounds.min, bounds.max), ([0, 0, 0], [6, 7, 4]));
}

#[test]
fn repeats_respect_the_limits() {
    let mut editor = common::editor();
    for (size, repeat) in [
        ([1, 1, 1], json!({"count": 0, "step": [1, 0, 0]})),
        ([1, 1, 1], json!({"count": 2, "step": [0, 0, 0]})),
        (
            [1, 1, 1],
            json!({"count": 2_000_000_000, "step": [1, 0, 0]}),
        ),
        ([1, 1, 1], json!({"count": 2, "step": [i32::MIN, 0, 0]})),
        // Too long a row, and too much work.
        ([1, 1, 1], json!({"count": 100, "step": [3, 0, 0]})),
        ([200, 200, 200], json!({"count": 50, "step": [1, 0, 0]})),
    ] {
        let add = operations(json!([{"op": "add_shape", "kind": "box", "color": "rust",
            "at": [0, 0, 0], "size": size, "repeat": repeat}]));
        assert!(editor.apply(Author::Person, &add).is_err(), "{repeat}");
    }
}
