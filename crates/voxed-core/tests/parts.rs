//! Parts: dividing a model, what sits on what, and poses.

mod common;

use std::collections::BTreeMap;

use common::{editor, everything, gun, model, operations};
use serde_json::{Value, json};
use voxed_core::document::Project;
use voxed_core::editor::{Author, Editor};
use voxed_core::files::{from_text, to_text};
use voxed_core::render::{Image, PictureRequest, Shot};
use voxed_core::session::{Look, PartsSummary, Session};

fn apply(editor: &mut Editor, value: Value) -> voxed_core::Result<()> {
    let done = editor.apply(Author::Agent, &operations(value));
    done.map(|_| ())
}

fn refused(editor: &mut Editor, value: Value) -> String {
    let before = editor.project().clone();
    let error = apply(editor, value).unwrap_err().message;
    assert_eq!(*editor.project(), before);
    error
}

/// Every cell of every part with its colour.
fn cells(editor: &Editor) -> BTreeMap<[i32; 3], u8> {
    let parts = editor.built().parts.iter();
    parts.flat_map(|part| part.grid.filled()).collect()
}

fn position(project: &Project, part: &str, point: &str) -> [f64; 3] {
    project.part(part).unwrap().point(point).unwrap().position
}

#[test]
fn splitting_shapes_does_not_change_the_model() {
    let below = json!({"op": "add_shape", "id": "under", "kind": "box", "color": "wood", "at": [-9, -9, 0], "size": [60, 60, 3]});
    for (shape, axis, at) in [
        (
            json!({"kind": "box", "at": [0, 0, 0], "size": [9, 7, 5], "mirror": {"x": 12}}),
            "y",
            3,
        ),
        (
            json!({"kind": "box", "at": [0, 0, 0], "size": [9, 7, 5], "repeat": {"count": 3, "step": [10, 0, 1]}}),
            "y",
            6,
        ),
        (
            json!({"kind": "cylinder", "at": [0, 0, 0], "size": [7, 9, 7], "axis": "y"}),
            "y",
            4,
        ),
        (
            json!({"kind": "wedge", "at": [0, 0, 0], "size": [6, 9, 5]}),
            "y",
            1,
        ),
        (
            json!({"kind": "voxels", "cells": [[0, 0, 0], [5, 0, 1], [0, 8, 2]]}),
            "x",
            2,
        ),
        (
            json!({"kind": "sphere", "at": [0, 0, 0], "size": [5, 5, 5], "repeat": {"count": 5, "step": [2, 6, 0]}}),
            "y",
            18,
        ),
        (
            json!({"kind": "sphere", "at": [0, 30, 0], "size": [5, 5, 5], "repeat": {"count": 5, "step": [2, -6, 0]}}),
            "y",
            11,
        ),
    ] {
        for mode in ["add", "recolor", "cut"] {
            let mut add = shape.clone();
            add["op"] = json!("add_shape");
            add["id"] = json!("one");
            add["mode"] = json!(mode);
            if mode != "cut" {
                add["color"] = json!("rust");
            }
            let over = json!({"op": "add_shape", "id": "over", "kind": "box", "color": "bone", "at": [1, 1, 1], "size": [2, 9, 1]});
            let mut editor = model(json!([below, add, over]));
            let before = cells(&editor);
            let split = json!([{"op": "split_shape", "id": "one", "axis": axis, "at": at, "new_id": "two"}]);
            apply(&mut editor, split).unwrap();
            assert_eq!(cells(&editor), before, "{shape} {mode}");
            let index = usize::from(axis == "y");
            let bounds = |id| editor.project().shape(id).unwrap().bounds();
            assert!(bounds("one").max[index] <= at && bounds("two").min[index] >= at);
            let order: Vec<_> = editor.project().shapes().map(|s| s.id.as_str()).collect();
            assert_eq!(order, ["under", "one", "two", "over"]);
        }
    }
}

#[test]
fn a_shape_that_cannot_be_split_says_why() {
    let mut editor = model(json!([
        {"op": "add_shape", "id": "box", "kind": "box", "color": "rust", "at": [0, 0, 0], "size": [9, 7, 5], "mirror": {"x": 12}},
        {"op": "add_shape", "id": "ball", "kind": "sphere", "color": "rust", "at": [0, 0, 0], "size": [5, 5, 5]},
        {"op": "add_shape", "id": "row", "kind": "box", "color": "rust", "at": [0, 0, 0], "size": [3, 3, 3], "repeat": {"count": 3, "step": [4, 0, 0]}}
    ]));
    for (id, axis, at, expected) in [
        ("box", "x", 4, "mirrored along x"),
        ("box", "y", 7, "use 1 to 6"),
        ("box", "y", 0, "covers 0 to 7"),
        ("ball", "z", 2, "cannot be cut"),
        ("row", "x", 5, "one of its copies"),
        ("row", "x", 12, "covers 0 to 11"),
        ("rod", "x", 1, "no shape called"),
    ] {
        let split = json!([{"op": "split_shape", "id": id, "axis": axis, "at": at, "new_id": "n"}]);
        let error = refused(&mut editor, split);
        assert!(error.contains(expected), "{id} {axis} {at}: {error}");
    }
    let taken = json!([{"op": "split_shape", "id": "box", "axis": "y", "at": 2, "new_id": "ball"}]);
    assert!(refused(&mut editor, taken).contains("already a shape"));
}

#[test]
fn shapes_move_by_pattern_and_keep_their_order() {
    let mut editor = everything();
    let point = json!([
        {"op": "set_point", "name": "top", "position": [0, 0, 9]},
        {"op": "add_part", "name": "lid", "on": {"part": "main", "point": "top"}},
        {"op": "move_shapes", "ids": ["*i*e", "ball", "hol*"], "except": ["spi*"], "to": "lid"}
    ]);
    apply(&mut editor, point).unwrap();
    let ids = |editor: &Editor, part: &str| -> Vec<String> {
        let part = editor.project().part(part).unwrap();
        part.shapes.iter().map(|shape| shape.id.clone()).collect()
    };
    assert_eq!(ids(&editor, "lid"), ["hole", "ball", "pipe", "stripe"]);
    assert_eq!(ids(&editor, "main"), ["base", "spike", "ramp", "voxels-1"]);
    let none = json!([{"op": "move_shapes", "ids": ["lamp*"], "to": "lid"}]);
    assert!(refused(&mut editor, none).contains("lamp*"));
    let there = json!([{"op": "move_shapes", "ids": ["ball"], "to": "lid"}]);
    assert!(refused(&mut editor, there).contains("already"));
    let apart = json!([{"op": "reorder_shape", "id": "ball", "after": "base"}]);
    assert!(refused(&mut editor, apart).contains("move_shapes"));
    editor.undo(Author::Person, 1).unwrap();
    assert_eq!(*editor.project(), *everything().project());
}

#[test]
fn a_cut_empties_only_its_own_part() {
    let mut editor = editor();
    apply(&mut editor, gun()).unwrap();
    let count = cells(&editor).len();
    let cut = json!([{"op": "add_shape", "id": "hole", "part": "stock", "kind": "box", "mode": "cut", "at": [-9, -9, -9], "size": [30, 30, 30]}]);
    apply(&mut editor, cut).unwrap();
    // The stock keeps the one row that the cut does not reach.
    assert_eq!(cells(&editor).len(), count - 3 * 9 * 4);
}

#[test]
fn what_sits_on_a_point_moves_with_it() {
    let mut editor = editor();
    apply(&mut editor, gun()).unwrap();
    let before = cells(&editor);
    let longer = json!([{"op": "set_point", "name": "front", "position": [2, 15, 5]}]);
    apply(&mut editor, longer).unwrap();
    let project = editor.project();
    assert_eq!(position(project, "handguard", "rail"), [0.0, 17.0, 5.0]);
    // The light and the mirrored handguard, whole; nothing else.
    let moved = before.iter().map(|(cell, color)| {
        let [x, y, z] = *cell;
        let front = y >= 12;
        ([x, if front { y + 3 } else { y }, z], *color)
    });
    assert_eq!(cells(&editor), moved.collect());

    let sideways = json!([{"op": "set_point", "name": "front", "position": [3, 15, 5]}]);
    apply(&mut editor, sideways).unwrap();
    assert_eq!(editor.project().shape("guard").unwrap().mirror.x, Some(3.0));

    let half = json!([{"op": "set_point", "name": "front", "position": [3, 15.5, 5]}]);
    assert!(refused(&mut editor, half).contains("carry: false"));
    let after = cells(&editor);
    let stay =
        json!([{"op": "set_point", "name": "front", "position": [3, 15.5, 5], "carry": false}]);
    apply(&mut editor, stay).unwrap();
    assert_eq!(cells(&editor), after);
    assert!(
        refused(
            &mut editor,
            json!([{"op": "remove_point", "name": "front"}])
        )
        .contains("handguard")
    );
}

#[test]
fn parts_are_put_elsewhere_renamed_and_removed() {
    let mut editor = editor();
    apply(&mut editor, gun()).unwrap();
    let onto = json!([
        {"op": "set_point", "name": "top", "position": [2, 6, 8]},
        {"op": "edit_part", "name": "light", "new_name": "lamp", "on": {"part": "body", "point": "top"}},
        {"op": "edit_part", "name": "stock", "new_name": "butt", "joint": null}
    ]);
    apply(&mut editor, onto).unwrap();
    let project = editor.project();
    assert_eq!(project.shape("lamp").unwrap().bounds().min, [1, 6, 7]);
    assert!(project.pose("folded").unwrap().contains_key("butt"));
    assert_eq!(
        project.joint(project.part("butt").unwrap()),
        [2.0, 0.0, 4.0]
    );

    for (bad, expected) in [
        (
            json!({"op": "edit_part", "name": "body", "on": {"part": "lamp", "point": "x"}}),
            "cannot sit on something",
        ),
        (
            json!({"op": "edit_part", "name": "handguard", "on": {"part": "handguard", "point": "rail"}}),
            "itself",
        ),
        (
            json!({"op": "edit_part", "name": "lamp", "on": {"part": "body", "point": "rail"}}),
            "it has: stock, front, muzzle and top",
        ),
        (
            json!({"op": "edit_part", "name": "lamp", "mount": {"point": "a", "position": [0, 0, 0]}}),
            "sits on nothing",
        ),
        (
            json!({"op": "edit_part", "name": "lamp"}),
            "nothing to change",
        ),
        (
            json!({"op": "edit_part", "name": "lamp", "new_name": "body"}),
            "already a part",
        ),
        (
            json!({"op": "add_part", "name": "scope", "on": {"part": "body", "point": "rail"}}),
            "set_point",
        ),
        (
            json!({"op": "add_part", "name": "scope", "on": {"part": "roof", "point": "rail"}}),
            "butt",
        ),
        (json!({"op": "remove_part", "name": "body"}), "so it stays"),
        (
            json!({"op": "set_pose", "name": "a", "parts": {"wing": {"turn": [0, 0, 1]}}}),
            "no part called",
        ),
        (
            json!({"op": "set_pose", "name": "a", "parts": {"butt": {"turn": [0, 0, 999]}}}),
            "-360 to 360",
        ),
        (
            json!({"op": "set_pose", "name": "a", "parts": {}}),
            "at least one part",
        ),
        (json!({"op": "remove_pose", "name": "a"}), "folded"),
        (
            json!({"op": "add_shape", "part": "roof", "kind": "box", "color": "rust", "at": [0, 0, 0], "size": [1, 1, 1]}),
            "no part called",
        ),
    ] {
        let error = refused(&mut editor, json!([bad]));
        assert!(error.contains(expected), "{bad}: {error}");
    }

    // Back on the handguard, which then cannot go alone.
    let back =
        json!([{"op": "edit_part", "name": "lamp", "on": {"part": "handguard", "point": "rail"}}]);
    apply(&mut editor, back).unwrap();
    assert_eq!(
        editor.project().shape("lamp").unwrap().bounds().min,
        [-1, 14, 4]
    );
    let gone = json!([{"op": "remove_part", "name": "handguard"}]);
    assert!(refused(&mut editor, gone).contains("lamp"));
    let gone = json!([
        {"op": "remove_part", "name": "handguard", "with_attached": true},
        {"op": "remove_part", "name": "butt"}
    ]);
    apply(&mut editor, gone).unwrap();
    assert_eq!(editor.project().parts.len(), 1);
    assert!(editor.project().poses.is_empty());
}

fn session() -> (tempfile::TempDir, Session) {
    let folder = tempfile::tempdir().unwrap();
    let mut session = Session::new(folder.path()).unwrap();
    session
        .create("gun.voxed.json", None, false, false)
        .unwrap();
    session.apply(Author::Agent, &operations(gun())).unwrap();
    (folder, session)
}

fn bounds(parts: &PartsSummary, name: &str) -> ([i32; 3], [i32; 3]) {
    let part = parts.parts.iter().find(|part| part.name == name).unwrap();
    let bounds = part.bounds.unwrap();
    (bounds.min, bounds.max)
}

#[test]
fn a_pose_turns_a_part_with_all_it_carries() {
    let (_folder, session) = session();
    let rest = session.parts(None, None).unwrap();
    let names: Vec<_> = rest.parts.iter().map(|part| part.name.as_str()).collect();
    assert_eq!(names, ["body", "stock", "handguard", "light"]);
    assert_eq!(rest.size, Some([4, 32, 8]));
    assert!(rest.overlaps.is_empty(), "{:?}", rest.overlaps);

    // Half a turn about x = 3, y = 0: beside the body.
    let folded = session.parts(Some(&json!("folded")), None).unwrap();
    assert_eq!(bounds(&folded, "stock"), ([3, 0, 2], [6, 10, 6]));
    assert!(folded.overlaps.is_empty(), "{:?}", folded.overlaps);
    assert_eq!(folded.size, Some([7, 22, 8]));

    // A quarter about x, counter-clockwise from +x: y becomes z. The light follows.
    let up = json!({"handguard": {"turn": [90, 0, 0], "move": [0, 0, 1]}});
    let up = session.parts(Some(&up), None).unwrap();
    assert_eq!(bounds(&up, "handguard"), ([1, 10, 6], [3, 14, 16]));
    assert_eq!(bounds(&up, "light"), ([-1, 11, 8], [1, 13, 12]));
    // The two rows of the handguard that stand in the body's top corner.
    assert_eq!(up.overlaps.len(), 1);
    assert_eq!(up.overlaps[0].parts, ["body", "handguard"]);
    assert_eq!(up.overlaps[0].cells, 2 * 2 * 2);
    assert_eq!(up.overlaps[0].bounds.min, [1, 10, 6]);

    // Between cells, half in and half out counts.
    let half = json!({"stock": {"move": [0, 0.5, 0]}});
    let half = session.parts(Some(&half), None).unwrap();
    assert_eq!(half.overlaps[0].cells, 3 * 4);
    let error = session.parts(Some(&json!("fold")), None).unwrap_err();
    assert!(error.message.contains("folded"));
    assert!(
        session
            .parts(Some(&json!({"stock": {"spin": 1}})), None)
            .is_err()
    );
}

fn picture(session: &Session, view: Shot, look: &Look) -> Image {
    let request = PictureRequest {
        view: Some(view),
        size: Some(300),
        ..PictureRequest::default()
    };
    session.capture(&request, look).unwrap().picture.image
}

#[test]
fn a_picture_of_a_pose_is_a_picture_of_the_model_standing_so() {
    let (_folder, posed) = session();
    let (_other, mut built) = session();
    // The same stock, modelled where the pose puts it.
    let there = json!([{"op": "edit_shape", "id": "arm", "at": [3, 0, 2]}]);
    built.apply(Author::Agent, &operations(there)).unwrap();
    let folded = Look {
        pose: Some(json!("folded")),
        ..Look::default()
    };
    for view in [Shot::Sheet, Shot::ThreeQuarter, Shot::Back] {
        let expected = picture(&built, view, &Look::default());
        assert!(picture(&posed, view, &folded) == expected, "{view:?}");
        assert!(picture(&posed, view, &Look::default()) != expected);
    }
}

#[test]
fn parts_can_be_shown_alone_or_left_out() {
    let (_folder, session) = session();
    let named = |names: &[&str]| names.iter().map(|name| (*name).to_owned()).collect();
    let only = Look {
        parts: named(&["body", "stock"]),
        ..Look::default()
    };
    // Hiding the handguard hides the light on it.
    let without = Look {
        hide: named(&["handguard"]),
        ..Look::default()
    };
    let one = picture(&session, Shot::Sheet, &only);
    assert!(one == picture(&session, Shot::Sheet, &without));
    let options = PictureRequest::default();
    let both = Look {
        hide: named(&["light"]),
        ..only
    };
    assert!(session.capture(&options, &both).is_err());
    let missing = Look {
        parts: named(&["scope"]),
        ..Look::default()
    };
    assert!(session.capture(&options, &missing).is_err());
}

#[test]
fn projects_with_parts_survive_saving() {
    let mut editor = editor();
    apply(&mut editor, gun()).unwrap();
    let text = to_text(editor.project()).unwrap();
    assert_eq!(from_text(&text).unwrap(), *editor.project());
    for (from, to, expected) in [
        (
            "\"on\": { \"part\": \"body\", \"point\": \"stock\" },",
            "",
            "sit on nothing",
        ),
        (
            "\"point\": \"stock\"",
            "\"point\": \"tail\"",
            "no point called",
        ),
        ("\"folded\"", "\"fol/ded\"", "not allowed"),
        (
            "\"part\": \"body\", \"point\": \"front\"",
            "\"part\": \"light\", \"point\": \"front\"",
            "no point called",
        ),
        (
            "\"parts\": [",
            "\"points\": [], \"parts\": [",
            "belongs in the part",
        ),
        (
            "\"id\": \"arm\",",
            "\"id\": \"arm\", \"part\": \"stock\",",
            "no `part`",
        ),
    ] {
        let changed = text.replacen(from, to, 1);
        assert_ne!(changed, text, "{from}\n{text}");
        let error = from_text(&changed).unwrap_err().message;
        assert!(error.contains(expected), "{from}: {error}");
    }
}

#[test]
fn points_of_old_files_go_into_the_part() {
    let old = to_text(everything().project()).unwrap();
    let point = r#"{ "name": "grip", "position": [1.5, 0, 2] }"#;
    let end = old.rfind('}').unwrap();
    let old = format!("{}, \"points\": [{point}] }}", old[..end].trim_end());
    let project = from_text(&old).unwrap();
    assert_eq!(position(&project, "main", "grip"), [1.5, 0.0, 2.0]);
    assert_eq!(from_text(&to_text(&project).unwrap()).unwrap(), project);
}

#[test]
fn parts_may_be_far_apart_but_not_fill_the_memory() {
    let mut editor = editor();
    let block = |part: &str, at: i32, size: i32| {
        json!([
            {"op": "set_point", "name": part, "position": [0, 0, 0]},
            {"op": "add_part", "name": part, "on": {"part": "main", "point": part}},
            {"op": "paint_voxels", "part": part, "color": "rust", "cells": [[at, 0, 0], [at + size - 1, size - 1, size - 1]]}
        ])
    };
    apply(&mut editor, block("near", -300, 10)).unwrap();
    apply(&mut editor, block("far", 300, 10)).unwrap();
    assert_eq!(editor.built().filled_bounds().unwrap().size()[0], 610);
    assert!(refused(&mut editor, block("wide", 0, 256)).contains("part \"wide\""));
    // Six of these are over 99 million cells, seven too many.
    let mut error = String::new();
    for number in 0..7 {
        match apply(&mut editor, block(&format!("huge-{number}"), 0, 255)) {
            Ok(()) => assert!(number < 6),
            Err(refused) => error = refused.message,
        }
    }
    assert!(error.contains("100000000"), "{error}");
    // All in one place, and answered all the same.
    assert_eq!(editor.project().parts.len(), 9);
}
