//! Project files, and staying inside the folder.

mod common;

use std::fs;

use common::{everything, operations};
use serde_json::json;
use voxed_core::editor::Author;
use voxed_core::error::Kind;
use voxed_core::export::Choice;
use voxed_core::files::{from_text, to_text};
use voxed_core::session::Session;

#[test]
fn a_project_survives_saving_and_is_easy_to_read() {
    let project = everything().project().clone();
    let text = to_text(&project).unwrap();
    assert_eq!(from_text(&text).unwrap(), project);
    assert!(
        text.contains("    { \"name\": \"rust\", \"color\": \"#864525\" },\n"),
        "{text}"
    );
    assert!(text.lines().all(|line| line.len() <= 100));
}

/// What version 1 files look like. Later versions must go on reading this one as it is.
#[test]
fn a_version_1_file_keeps_loading() {
    let text = include_str!("projects/version-1.voxed.json");
    let project = from_text(text).unwrap();
    assert_eq!(project.shapes().count(), 8);
    assert_eq!(to_text(&project).unwrap(), text);
}

#[test]
fn files_that_would_lose_something_are_refused() {
    let text = to_text(everything().project()).unwrap();
    let newer = text.replace("\"version\": 1", "\"version\": 2");
    assert!(from_text(&newer).unwrap_err().message.contains("version 1"));
    let unknown = text.replace("\"name\": \"main\"", "\"name\": \"main\", \"weight\": 3");
    assert!(from_text(&unknown).unwrap_err().message.contains("weight"));
    let twice = text.replace("\"id\": \"ball\"", "\"id\": \"base\"");
    assert!(
        from_text(&twice)
            .unwrap_err()
            .message
            .contains("two shapes")
    );
    let huge = text.replace("[20, 14, 4]", "[20, 14, 400000]");
    assert!(from_text(&huge).unwrap_err().message.contains("1 to 255"));
    for not_ours in ["", "[]", "{}", "{\"format\": \"other\"}"] {
        assert!(from_text(not_ours).is_err());
    }
}

fn session(folder: &std::path::Path) -> Session {
    let mut session = Session::new(folder).unwrap();
    session.create("a.voxed.json", None, false, false).unwrap();
    let paint = json!([{"op": "paint_voxels", "color": "rust", "cells": [[0, 0, 0]]}]);
    session.apply(Author::Person, &operations(paint)).unwrap();
    session
}

#[test]
fn unsaved_and_foreign_changes_are_not_lost_quietly() {
    let folder = tempfile::tempdir().unwrap();
    let mut session = session(folder.path());
    let conflict = |result: voxed_core::Result<()>| {
        assert_eq!(result.unwrap_err().kind, Kind::Conflict);
    };
    conflict(session.create("b.voxed.json", None, false, false));
    session.save(None, false).unwrap();
    session.create("b.voxed.json", None, false, false).unwrap();
    conflict(session.create("a.voxed.json", None, false, false));
    session.open("a.voxed.json", false).unwrap();
    assert!(!session.describe().unwrap().unsaved_changes);

    fs::write(folder.path().join("a.voxed.json"), "{}").unwrap();
    conflict(session.save(None, false).map(|_| ()));
    session.save(None, true).unwrap();
    session.open("a.voxed.json", false).unwrap();

    // Undoing past a save is a change too.
    let paint = json!([{"op": "paint_voxels", "color": "rust", "cells": [[1, 0, 0]]}]);
    session.apply(Author::Person, &operations(paint)).unwrap();
    session.save(None, false).unwrap();
    session.undo(Author::Person, 1).unwrap();
    conflict(session.open("a.voxed.json", false));
}

#[test]
fn paths_cannot_leave_the_folder() {
    let outer = tempfile::tempdir().unwrap();
    let folder = outer.path().join("inside");
    fs::create_dir(&folder).unwrap();
    let session = session(&folder);
    let absolute = outer.path().join("x.vox");
    for bad in [
        "../x.vox",
        "a/../../x.vox",
        "a/../x.vox",
        "/x.vox",
        absolute.to_str().unwrap(),
    ] {
        let error = session.export(bad, &Choice::Whole).unwrap_err();
        assert_eq!(error.kind, Kind::OutsideFolder, "{bad}: {error}");
    }
    for bad in ["", ".vox", "x", "x.png", "x.vox/", "sub/", "x\0.vox"] {
        assert!(session.export(bad, &Choice::Whole).is_err(), "{bad:?}");
    }
    assert!(!absolute.exists());
    session.export("new/sub/x.vox", &Choice::Whole).unwrap();
    session
        .export(
            folder
                .canonicalize()
                .unwrap()
                .join("y.vox")
                .to_str()
                .unwrap(),
            &Choice::Whole,
        )
        .unwrap();
    assert!(folder.join("new/sub/x.vox").exists() && folder.join("y.vox").exists());
}

#[cfg(unix)]
#[test]
fn links_cannot_lead_out_of_the_folder() {
    use std::os::unix::fs::symlink;

    let outer = tempfile::tempdir().unwrap();
    let folder = outer.path().join("inside");
    let secret = outer.path().join("secret");
    fs::create_dir(&folder).unwrap();
    fs::create_dir(&secret).unwrap();
    fs::write(
        secret.join("p.voxed.json"),
        to_text(everything().project()).unwrap(),
    )
    .unwrap();
    fs::write(secret.join("keep.vox"), "keep").unwrap();
    symlink(&secret, folder.join("out")).unwrap();
    symlink("../secret", folder.join("relative")).unwrap();
    symlink(secret.join("p.voxed.json"), folder.join("p.voxed.json")).unwrap();
    symlink(secret.join("keep.vox"), folder.join("keep.vox")).unwrap();
    symlink(secret.join("new.vox"), folder.join("dangling.vox")).unwrap();

    let mut session = session(&folder);
    for bad in ["out/p.voxed.json", "relative/p.voxed.json", "p.voxed.json"] {
        let error = session.open(bad, true).unwrap_err();
        assert_eq!(error.kind, Kind::OutsideFolder, "{bad}: {error}");
    }
    for bad in [
        "out/x.vox",
        "relative/x.vox",
        "out/new/x.vox",
        "keep.vox",
        "dangling.vox",
    ] {
        assert!(session.export(bad, &Choice::Whole).is_err(), "{bad}");
    }
    assert_eq!(fs::read(secret.join("keep.vox")).unwrap(), b"keep");
    assert_eq!(fs::read_dir(&secret).unwrap().count(), 2);
}

#[test]
fn points_are_exported_in_the_files_own_cells() {
    let folder = tempfile::tempdir().unwrap();
    let mut session = session(folder.path());
    session.export("a.vox", &Choice::Whole).unwrap();
    assert!(!folder.path().join("a.points.json").exists());

    // Growing the model downwards moves the crop, and the point with it.
    let grow = json!([
        {"op": "paint_voxels", "color": "rust", "cells": [[-4, 0, -2]]},
        {"op": "set_point", "name": "grip", "position": [0.5, 0, 1]}
    ]);
    session.apply(Author::Person, &operations(grow)).unwrap();
    session.export("a.vox", &Choice::Whole).unwrap();
    let read = || -> serde_json::Value {
        serde_json::from_slice(&fs::read(folder.path().join("a.points.json")).unwrap()).unwrap()
    };
    assert_eq!(
        read(),
        json!({"model": "a.vox", "size": [5, 1, 3], "points": {"grip": [4.5, 0, 3]}})
    );
    let remove = json!([{"op": "remove_point", "name": "grip"}]);
    session.apply(Author::Person, &operations(remove)).unwrap();
    session.export("a.vox", &Choice::Whole).unwrap();
    assert_eq!(read()["points"], json!({}));
}

#[test]
fn an_untitled_project_gets_its_file_when_saved() {
    let folder = tempfile::tempdir().unwrap();
    let chosen = tempfile::tempdir().unwrap();
    let mut session = Session::new(folder.path()).unwrap();
    session.create_untitled(false).unwrap();
    assert!(session.describe().unwrap().file.is_none());
    assert_eq!(session.save(None, false).unwrap_err().kind, Kind::Conflict);
    let add = json!([{ "op": "add_shape", "kind": "box", "color": "steel", "at": [0, 0, 0], "size": [1, 1, 1] }]);
    session.apply(Author::Person, &operations(add)).unwrap();
    session.save_in(chosen.path(), "b.voxed.json").unwrap();
    assert_eq!(session.describe().unwrap().name, "b");
    session.undo(Author::Person, 1).unwrap();
    assert_eq!(session.describe().unwrap().name, "b");
    assert_eq!(
        session.folder().unwrap(),
        chosen.path().canonicalize().unwrap()
    );
    session.save(None, false).unwrap();
    assert!(chosen.path().join("b.voxed.json").exists());
    // A folder that cannot be used leaves everything as it was.
    assert!(
        session
            .save_in(&folder.path().join("missing"), "c.voxed.json")
            .is_err()
    );
    session.save(None, false).unwrap();
}

#[test]
fn a_project_without_a_folder_can_be_edited_but_not_written() {
    let chosen = tempfile::tempdir().unwrap();
    let mut session = Session::without_folder().unwrap();
    assert!(session.folder().is_none());
    let add = json!([{ "op": "add_shape", "kind": "box", "color": "steel", "at": [0, 0, 0], "size": [1, 1, 1] }]);
    session.apply(Author::Agent, &operations(add)).unwrap();
    assert!(session.save(Some("a.voxed.json"), false).is_err());
    assert!(session.open("a.voxed.json", true).is_err());
    assert!(session.create("a.voxed.json", None, true, true).is_err());
    assert!(session.export("a.vox", &Choice::Whole).is_err());
    session.save_in(chosen.path(), "a.voxed.json").unwrap();
    session.export("a.vox", &Choice::Whole).unwrap();
}

#[test]
fn saving_during_a_drag_leaves_the_drag_out() {
    let folder = tempfile::tempdir().unwrap();
    let mut session = Session::new(folder.path()).unwrap();
    session.create("a.voxed.json", None, false, false).unwrap();
    let add = json!([{ "op": "add_shape", "id": "box", "kind": "box", "color": "steel", "at": [0, 0, 0], "size": [1, 1, 1] }]);
    session.apply(Author::Person, &operations(add)).unwrap();
    let drag = json!([{ "op": "edit_shape", "id": "box", "move_by": [3, 0, 0] }]);
    session.try_out(&operations(drag)).unwrap();
    session.save(None, false).unwrap();
    let text = std::fs::read_to_string(folder.path().join("a.voxed.json")).unwrap();
    assert_eq!(
        from_text(&text).unwrap().shape("box").unwrap().bounds().min[0],
        0
    );
    // The drag is still work to lose.
    assert!(session.has_unsaved_changes());
    session.finish_trial(true).unwrap();
    assert!(session.describe().unwrap().unsaved_changes);
}
