//! Exported parts, put together again by the game's own reader.

mod common;

/// Unchanged copies of the files with these names in `dungeon_and_friends/rust/src`. Copy them
/// again when those change; do not edit them here. `rig` is the exception, and says why.
#[allow(dead_code, clippy::all)]
#[path = "game_reader"]
mod characters {
    pub mod manifest;
    pub mod rig;
}
#[allow(dead_code, clippy::all)]
#[path = "game_reader"]
mod utils {
    pub mod text;
}
#[allow(dead_code, clippy::all)]
#[path = "game_reader"]
mod voxel {
    pub mod edit {
        pub type Point = [f64; 3];
    }
    pub mod model;
}

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use characters::manifest::load_rig;
use common::{gun, operations};
use serde_json::{Value, json};
use voxed_core::editor::Author;
use voxed_core::export::Choice;
use voxed_core::session::Session;

fn session(folder: &Path) -> Session {
    let mut session = Session::new(folder).unwrap();
    session
        .create("gun.voxed.json", None, false, false)
        .unwrap();
    session.apply(Author::Agent, &operations(gun())).unwrap();
    session
}

type Cells = BTreeMap<String, Vec<([i32; 3], [u8; 4])>>;

/// What the game should end up with: every part where it is in the project.
fn expected(session: &Session) -> Cells {
    let editor = session.editor().unwrap();
    let project = editor.project();
    let parts = project.parts.iter().zip(&editor.built().parts);
    let cells = parts.map(|(part, built)| {
        let filled = built.grid.filled().map(|(cell, color)| {
            let [r, g, b] = project.palette.rgb(color);
            (cell, [r, g, b, 255])
        });
        (part.name.clone(), filled.collect())
    });
    cells.collect()
}

fn read(path: &Path) -> Value {
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

#[test]
fn the_game_puts_the_parts_where_the_project_has_them() {
    let folder = tempfile::tempdir().unwrap();
    let session = session(folder.path());
    for (choice, files) in [(Choice::Whole, 2), (Choice::Separate, 9)] {
        let folder = tempfile::tempdir().unwrap();
        let done = session
            .export_to(folder.path(), "gun.vox", &choice)
            .unwrap();
        assert_eq!(fs::read_dir(folder.path()).unwrap().count(), files);
        assert_eq!(done.also_written.len() + 1, files);
        assert_eq!(done.parts.len(), 4);
        let rig = load_rig(&folder.path().join("gun.rig.json")).unwrap();
        assert_eq!(rig.at_rest(), expected(&session), "{choice:?}");
    }
}

#[test]
fn a_rig_has_all_a_game_needs_to_pose_and_swap() {
    let folder = tempfile::tempdir().unwrap();
    let session = session(folder.path());
    session.export("gun.vox", &Choice::Separate).unwrap();
    let whole = read(&folder.path().join("gun.rig.json"));
    let stock = json!({
        "name": "stock",
        "model": "gun.stock.vox",
        // The project's [3, 0, 4] in the stock's own cells, which start at [0, -10, 2].
        "joint": [3, 10, 2],
        // The same place in the body's, which start at [0, 0, 0].
        "attach": [3, 0, 4],
        "parent": "body",
        "mount": {"point": "stock", "position": [2, 10, 2]},
    });
    let parts = whole["parts"].as_array().unwrap();
    assert_eq!(parts[0]["name"], "body");
    assert_eq!(parts[0]["points"]["muzzle"], json!([2, 24, 5.5]));
    assert!(parts.contains(&stock), "{whole:#}");
    assert_eq!(
        whole["poses"],
        json!({"folded": {"stock": {"turn": [0, 0, 180], "move": [0, 0, 0]}}})
    );

    // On its own a part has no parent, and says where it goes.
    let alone = read(&folder.path().join("gun.stock.rig.json"));
    let part = &alone["parts"][0];
    assert_eq!(part["mount"], stock["mount"]);
    assert_eq!(part.get("parent"), None);
    assert_eq!(alone["poses"], whole["poses"]);
    let rig = load_rig(&folder.path().join("gun.stock.rig.json")).unwrap();
    assert_eq!(rig.at_rest()["stock"], expected(&session)["stock"]);
}

#[test]
fn one_part_can_be_exported_and_old_files_are_pointed_out() {
    let folder = tempfile::tempdir().unwrap();
    let session = session(folder.path());
    session.export("gun.vox", &Choice::Separate).unwrap();
    let whole = session.export("gun.vox", &Choice::Whole).unwrap();
    let left = whole.left_from_before.iter();
    let left: Vec<_> = left.filter_map(|path| path.file_name()?.to_str()).collect();
    assert_eq!(left.len(), 8);
    assert!(left.contains(&"gun.light.vox"), "{left:?}");

    let light = Choice::Part("light".to_owned());
    let done = session.export("small light.vox", &light).unwrap();
    assert_eq!(done.model.unwrap().size, [2, 4, 2]);
    assert!(done.left_from_before.is_empty());
    let rig = read(&folder.path().join("small light.rig.json"));
    assert_eq!(rig["parts"][0]["model"], "small light.vox");
    assert_eq!(rig["parts"][0]["mount"]["point"], "rail");

    let missing = session.export("a.vox", &Choice::Part("scope".to_owned()));
    assert!(missing.unwrap_err().message.contains("stock"));
}

#[test]
fn a_part_without_voxels_is_named() {
    let folder = tempfile::tempdir().unwrap();
    let mut session = session(folder.path());
    let empty = json!([{"op": "remove_shape", "id": "lamp"}]);
    session.apply(Author::Agent, &operations(empty)).unwrap();
    for choice in [Choice::Whole, Choice::Separate] {
        let error = session.export("gun.vox", &choice).unwrap_err();
        assert!(error.message.contains("light"), "{error}");
    }
    assert!(!folder.path().join("gun.vox").exists());
}
