//! What `check` tells about a model.

mod common;

use common::{editor, gun, model};
use serde_json::{Value, json};
use voxed_core::editor::Editor;
use voxed_core::session::{Check, Session};

fn checked(editor: &Editor, part: Option<&str>, voxel_metres: Option<f64>) -> Check {
    // Through a session, as a tool call goes, so the model is put in a file first.
    let folder = tempfile::tempdir().unwrap();
    let text = voxed_core::files::to_text(editor.project()).unwrap();
    std::fs::write(folder.path().join("a.voxed.json"), text).unwrap();
    let mut session = Session::new(folder.path()).unwrap();
    session.open("a.voxed.json", false).unwrap();
    session.check(part, voxel_metres).unwrap()
}

fn cells(list: Value) -> Editor {
    model(json!([{"op": "paint_voxels", "color": "rust", "cells": list}]))
}

#[test]
fn voxels_joined_only_by_an_edge_or_corner_are_loose() {
    let check = checked(
        &cells(json!([
            [0, 0, 0],
            [1, 0, 0],
            [1, 1, 0],
            [2, 2, 0],
            [2, 2, 1],
            [9, 9, 9]
        ])),
        None,
        None,
    );
    assert_eq!(check.loose_voxels, 3);
    let pieces: Vec<_> = check.loose.iter().map(|piece| piece.voxels).collect();
    assert_eq!(pieces, [2, 1]);
    assert_eq!(check.loose[0].bounds.min, [2, 2, 0]);
    assert_eq!(check.loose[0].bounds.max, [3, 3, 2]);
}

#[test]
fn sizes_triangles_and_colours_are_counted() {
    let editor = model(json!([
        {"op": "add_shape", "kind": "box", "color": "steel", "at": [0, 0, 0], "size": [4, 70, 10]}
    ]));
    let check = checked(&editor, None, None);
    assert_eq!(check.size, Some([4, 70, 10]));
    assert_eq!(check.metres, Some([0.01, 0.175, 0.025]));
    assert_eq!((check.voxels, check.triangles), (2800, Some(12)));
    assert_eq!((check.loose_voxels, check.loose.len()), (0, 0));
    assert!(check.parts.is_empty());
    let colors = editor.project().palette.colors.len();
    assert_eq!(check.unused_colors.len(), colors - 1);
    assert!(!check.unused_colors.contains(&"steel".to_owned()));
}

#[test]
fn an_empty_model_has_no_size() {
    let check = checked(&editor(), None, None);
    assert_eq!((check.size, check.metres, check.voxels), (None, None, 0));
}

#[test]
fn parts_are_told_apart() {
    let Value::Array(operations) = gun() else {
        panic!("a list");
    };
    let editor = model(Value::Array(operations));
    let whole = checked(&editor, None, None);
    let names: Vec<_> = whole.parts.iter().map(|part| &part.name[..]).collect();
    assert_eq!(names, ["body", "stock", "handguard", "light"]);
    // Parts that only touch each other are not loose: each is looked at by itself.
    assert_eq!(whole.loose_voxels, 0);
    let one = checked(&editor, Some("stock"), Some(0.03));
    assert_eq!(one.size, Some([3, 10, 4]));
    assert_eq!(one.metres, Some([0.09, 0.3, 0.12]));
    assert!(one.parts.is_empty());
    // The colours of other parts are still in use.
    assert!(!one.unused_colors.contains(&"gunmetal".to_owned()));
}

#[test]
fn many_loose_pieces_are_only_counted() {
    let dots: Vec<_> = (0..20).map(|n| [n * 2, 0, 0]).collect();
    let check = checked(&cells(json!(dots)), None, None);
    assert_eq!(check.loose_voxels, 19);
    assert_eq!((check.loose.len(), check.more_loose_pieces), (12, Some(7)));
}
