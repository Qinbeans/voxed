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

/// As the README tells whoever writes a reader: turn by the point's turn less the mount's, then
/// put the mount on the point.
fn mounted(cells: &[[i32; 3]], entry: &Value, point: [f64; 3], turn: i64) -> Vec<[i32; 3]> {
    let mount = &entry["mount"];
    let quarters = (turn - mount["turn"].as_i64().unwrap_or(0)).rem_euclid(360) / 90;
    let turned = |[x, y, z]: [f64; 3]| {
        let quarter = |[x, y, z]: [f64; 3], _| [z, y, -x];
        (0..quarters).fold([x, y, z], quarter)
    };
    let from: [f64; 3] = serde_json::from_value(mount["position"].clone()).unwrap();
    let from = turned(from);
    let mut placed: Vec<[i32; 3]> = cells
        .iter()
        .map(|cell| {
            let middle = turned(cell.map(|n| f64::from(n) + 0.5));
            std::array::from_fn(|i| (middle[i] - from[i] + point[i]).floor() as i32)
        })
        .collect();
    placed.sort_unstable();
    placed
}

#[test]
fn a_game_can_swap_a_part_onto_a_turned_point() {
    let folder = tempfile::tempdir().unwrap();
    let mut session = session(folder.path());
    session
        .save_part("light", "light.voxed.json", false, false)
        .unwrap();
    let mut change = operations(json!([
        {"op": "set_point", "name": "left", "position": [0, 6, 4], "turn": 270},
        {"op": "add_part", "name": "lamp", "on": {"part": "body", "point": "left"}, "file": "light.voxed.json"}
    ]));
    session.load(&mut change).unwrap();
    session.apply(Author::Agent, &change).unwrap();
    session.export("gun.vox", &Choice::Separate).unwrap();
    let rig = read(&folder.path().join("gun.rig.json"));
    let entry = |name: &str| {
        let mut parts = rig["parts"].as_array().unwrap().iter();
        parts.find(|part| part["name"] == name).unwrap()
    };
    assert_eq!(entry("body")["turns"], json!({"left": 270}));
    assert_eq!(entry("lamp")["mount"]["turn"], 270);
    assert_eq!(entry("light")["mount"].get("turn"), None);
    assert_eq!(entry("light").get("turns"), None);

    let own = |name: &str| {
        let path = folder.path().join(format!("gun.{name}.vox"));
        let model = voxel::model::VoxelModel::read(&path).unwrap();
        let cells = model.cells().map(|((x, y, z), _)| [x, y, z]);
        cells.collect::<Vec<_>>()
    };
    let there = |part: &str| -> Vec<[i32; 3]> {
        let mut cells: Vec<_> = expected(&session)[part].iter().map(|(c, _)| *c).collect();
        cells.sort_unstable();
        cells
    };
    // The body starts at [0, 0, 0], so its cells are the project's.
    let left = [0.0, 6.0, 4.0];
    for part in ["light", "lamp"] {
        let placed = mounted(&own(part), entry(part), left, 270);
        assert_eq!(placed, there("lamp"), "{part}");
    }
}

/// `Track::sample` of `characters/rig.rs`: straight from one key to the next.
fn sample(keys: &[(f64, [f64; 3])], time: f64) -> [f64; 3] {
    if time <= keys[0].0 {
        return keys[0].1;
    }
    let pair = keys.windows(2).find(|p| time >= p[0].0 && time <= p[1].0);
    pair.map_or(keys[keys.len() - 1].1, |pair| {
        let share = (time - pair[0].0) / (pair[1].0 - pair[0].0);
        std::array::from_fn(|i| pair[0].1[i] + (pair[1].1[i] - pair[0].1[i]) * share)
    })
}

#[test]
fn the_game_reads_clips_as_they_are_played_here() {
    let folder = tempfile::tempdir().unwrap();
    let mut session = session(folder.path());
    let clips = json!([
        {"op": "set_clip", "name": "fold", "duration": 0.5, "loop": true, "tracks": {
            "stock": [{"at": 0, "then": "ease"}, {"at": 0.25, "turn": [0, 0, 180], "then": "hold"}, {"at": 0.5}]
        }},
        {"op": "set_clip", "name": "reload", "duration": 2, "tracks": {
            "light": [{"at": 0, "then": "ease_in"}, {"at": 1, "move": [0, 3, -40], "then": "hold"}, {"at": 1.5, "move": [0, 0, -20], "then": "ease_out"}, {"at": 2}],
            "stock": [{"at": 1, "turn": [10, 0, 0]}]
        }, "markers": [{"name": "magazine_out", "at": 0.5}]}
    ]);
    session.apply(Author::Agent, &operations(clips)).unwrap();
    session.export("gun.vox", &Choice::Separate).unwrap();
    let path = folder.path().join("gun.rig.json");
    let read_clips = characters::manifest::load_clips(&path).unwrap();
    let rig = read(&path);
    let project = session.editor().unwrap().project();
    for (name, clip) in &project.clips {
        let theirs = &read_clips[name];
        assert_eq!(theirs.duration, clip.duration);
        assert_eq!(theirs.looping, clip.looping);
        for track in &theirs.tracks {
            let keys: Vec<_> = track
                .keys
                .iter()
                .map(|key| (key.time, key.angles))
                .collect();
            let shown = rig["clips"][name]["tracks"].as_array().unwrap();
            let shown = shown.iter().find(|shown| shown["part"] == track.part);
            let moves = shown.unwrap().get("moves").cloned();
            let moves: Vec<(f64, [f64; 3])> = moves.map_or(vec![(0.0, [0.0; 3])], |moves| {
                serde_json::from_value(moves).unwrap()
            });
            for step in 0..=(clip.duration * 48.0) as usize {
                let time = step as f64 / 48.0;
                // The end of a clip that loops is its start.
                if clip.looping && time == clip.duration {
                    continue;
                }
                let ours = clip.pose(time)[&track.part];
                let close = |a: [f64; 3], b: [f64; 3], off: f64| {
                    a.iter().zip(b).all(|(a, b)| (a - b).abs() <= off)
                };
                // Sixteen straight pieces for a curve.
                assert!(close(sample(&keys, time), ours.turn, 0.6), "{name} {time}");
                assert!(
                    close(sample(&moves, time), ours.shift, 0.1),
                    "{name} {time}"
                );
            }
        }
    }
    let markers = &rig["clips"]["reload"]["markers"];
    assert_eq!(*markers, json!([{"name": "magazine_out", "at": 0.5}]));
    // A part's own file has only its own movement.
    let light = read(&folder.path().join("gun.light.rig.json"));
    assert_eq!(light["clips"].as_object().unwrap().len(), 1);
    assert_eq!(
        light["clips"]["reload"]["tracks"].as_array().unwrap().len(),
        1
    );
}
