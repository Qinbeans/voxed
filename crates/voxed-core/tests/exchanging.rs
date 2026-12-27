//! Parts from other project files: exchanged, added, saved, and turned to fit.

mod common;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;

use common::{editor, everything, gun, operations};
use serde_json::{Value, json};
use voxed_core::document::{Mount, Project};
use voxed_core::editor::{Author, Editor};
use voxed_core::files::{from_text, to_text};
use voxed_core::operations::Operation;
use voxed_core::posing::placements;
use voxed_core::render::{Image, PictureRequest};
use voxed_core::session::{Edited, Look, Session};

struct Bench {
    folder: tempfile::TempDir,
    session: Session,
}

impl Bench {
    /// The gun, saved as `gun.voxed.json`.
    fn new() -> Self {
        let folder = tempfile::tempdir().unwrap();
        let mut session = Session::new(folder.path()).unwrap();
        session
            .create("gun.voxed.json", None, false, false)
            .unwrap();
        let mut bench = Self { folder, session };
        bench.apply(gun());
        bench.session.save(None, false).unwrap();
        bench
    }

    fn try_apply(&mut self, value: Value) -> voxed_core::Result<Edited> {
        let mut operations = operations(value);
        self.session.load(&mut operations)?;
        self.session.apply(Author::Agent, &operations)
    }

    fn apply(&mut self, value: Value) -> Edited {
        self.try_apply(value).unwrap()
    }

    fn refused(&mut self, value: Value) -> String {
        let before = self.project().clone();
        let error = self.try_apply(value).unwrap_err().message;
        assert_eq!(*self.project(), before);
        error
    }

    fn project(&self) -> &Project {
        self.session.editor().unwrap().project()
    }

    /// A part file made of operations, with a mount.
    fn part_file(&self, file: &str, mount: Value, shapes: Value) {
        let mut editor = editor();
        let mut all = operations(shapes);
        all.extend(operations(
            json!([{"op": "edit_part", "name": "main", "mount": mount}]),
        ));
        editor.apply(Author::Agent, &all).unwrap();
        self.write(file, editor.project());
    }

    fn write(&self, file: &str, project: &Project) {
        let path = self.folder.path().join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, to_text(project).unwrap()).unwrap();
    }

    fn read(&self, file: &str) -> Project {
        from_text(&fs::read_to_string(self.folder.path().join(file)).unwrap()).unwrap()
    }

    /// A handguard that is six cells longer, with a rail further forward.
    fn long_handguard(&self, rail: &str) {
        self.part_file(
            "parts/long.voxed.json",
            json!({"point": "front", "position": [0, 0, 0]}),
            json!([
                {"op": "add_shape", "id": "guard", "kind": "box", "color": "oil-black", "at": [-1, 0, -2], "size": [2, 16, 4]},
                {"op": "set_point", "name": rail, "position": [-2, 8, 0]}
            ]),
        );
    }

    fn picture(&self, look: &Look) -> Image {
        let options = PictureRequest::default().options().unwrap();
        self.session.capture(&options, look).unwrap().picture.image
    }
}

type Cells = BTreeMap<[i32; 3], [u8; 3]>;

fn cells(editor: &Editor, part: &str) -> Cells {
    let project = editor.project();
    let built = &editor.built().parts[project.part_index(part).unwrap()];
    let filled = built.grid.filled();
    filled
        .map(|(cell, color)| (cell, project.palette.rgb(color)))
        .collect()
}

/// Worked out here by itself: a cell turned around the y axis through the origin.
fn turned([x, y, z]: [i32; 3], turn: u16) -> [i32; 3] {
    match turn {
        0 => [x, y, z],
        90 => [z, y, -x - 1],
        180 => [-x - 1, y, -z - 1],
        _ => [-z - 1, y, x],
    }
}

#[test]
fn every_kind_of_shape_turns_to_fit_its_point() {
    let mut bench = Bench::new();
    let mut lopsided = everything();
    let more = operations(json!([
        {"op": "edit_part", "name": "main", "mount": {"point": "rail", "position": [0, 0, 0]}},
        {"op": "add_shape", "id": "beam", "kind": "line", "section": "box", "color": "wood", "from": [0, 20, 0], "to": [9, 26, 4], "thickness": [2, 5]},
        {"op": "add_shape", "id": "round", "kind": "line", "color": "rust", "from": [0, 20, 20], "to": [5, 33, 28], "thickness": 4},
        {"op": "add_shape", "id": "row", "kind": "wedge", "direction": "-y", "flat": "+x", "color": "bone", "at": [20, 0, 0], "size": [3, 4, 5], "repeat": {"count": 3, "step": [4, 0, 6]}},
        {"op": "add_shape", "id": "pair", "kind": "cone", "direction": "+x", "color": "steel", "at": [30, 0, 30], "size": [5, 6, 4], "mirror": {"x": 28.5, "z": 28}}
    ]));
    lopsided.apply(Author::Agent, &more).unwrap();
    bench.write("odd.voxed.json", lopsided.project());
    let flat = cells(&lopsided, "main");
    for turn in [0, 90, 180, 270] {
        bench.apply(json!([
            {"op": "set_point", "name": "side", "position": [5, 7, -3], "turn": turn},
            {"op": "add_part", "name": "odd", "on": {"part": "body", "point": "side"}, "file": "odd.voxed.json"}
        ]));
        let expected: Cells = flat
            .iter()
            .map(|(cell, color)| {
                let [x, y, z] = turned(*cell, turn);
                ([x + 5, y + 7, z - 3], *color)
            })
            .collect();
        let have = cells(bench.session.editor().unwrap(), "odd");
        assert!(have == expected, "turned by {turn}");

        // Turning the point turns what sits on it.
        let next = (turn + 90) % 360;
        bench.apply(
            json!([{"op": "set_point", "name": "side", "position": [5, 7, -3], "turn": next}]),
        );
        let expected: BTreeSet<[i32; 3]> = flat
            .keys()
            .map(|cell| {
                let [x, y, z] = turned(*cell, next);
                [x + 5, y + 7, z - 3]
            })
            .collect();
        let have = cells(bench.session.editor().unwrap(), "odd");
        assert!(have.into_keys().collect::<BTreeSet<_>>() == expected);
        bench.apply(json!([{"op": "remove_part", "name": "odd"}]));
    }
    let error = bench.refused(json!([
        {"op": "set_point", "name": "side", "position": [5, 7, -3], "turn": 45}
    ]));
    assert!(error.contains("0, 90, 180 or 270"), "{error}");
}

#[test]
fn turned_poses_do_the_same_to_a_turned_part() {
    let mut bench = Bench::new();
    let stand = json!({"turn": [20, -35, 130], "move": [1, 2, 3]});
    bench.apply(json!([
        {"op": "set_pose", "name": "odd", "parts": {"light": stand}},
        {"op": "set_pose", "name": "edge", "parts": {"light": {"turn": [30, 90, 10]}}},
        {"op": "set_pose", "name": "plain", "parts": {"light": {"turn": [0, 0, 40]}}}
    ]));
    let before = bench.project().clone();
    bench.apply(json!([
        {"op": "set_point", "part": "handguard", "name": "rail", "position": [0, 14, 5], "turn": 90}
    ]));
    let after = bench.project().clone();
    let light = before.part_index("light").unwrap();
    // Around the point [0, 14, 5].
    let quarter = |[x, y, z]: [f64; 3]| [z - 5.0, y, 5.0 - x];
    for pose in ["odd", "edge", "plain"] {
        let old = placements(&before, &before.poses[pose]).unwrap()[light];
        let new = placements(&after, &after.poses[pose]).unwrap()[light];
        for at in [[0.0, 0.0, 0.0], [3.0, 1.0, -7.0], [-2.0, 20.0, 9.5]] {
            let (one, other) = (quarter(old.position(at)), new.position(quarter(at)));
            let close = one.iter().zip(other).all(|(a, b)| (a - b).abs() < 1e-5);
            assert!(close, "{pose}: {one:?} {other:?}");
        }
    }
}

#[test]
fn an_exchanged_part_carries_what_sat_on_the_old_one() {
    let mut bench = Bench::new();
    bench.long_handguard("rail");
    let before = bench.project().clone();
    let light = cells(bench.session.editor().unwrap(), "light");
    let done = bench.apply(json!([
        {"op": "exchange_part", "part": "handguard", "file": "parts/long.voxed.json"}
    ]));
    let arrival = &done.arrivals[0];
    assert_eq!((arrival.part.as_str(), arrival.shapes), ("handguard", 1));
    assert!(arrival.left_off.is_empty() && arrival.renamed_shapes.is_empty());
    assert!(arrival.renamed_colors.is_empty());

    let project = bench.project();
    let new = project.part("handguard").unwrap();
    assert_eq!(new.on, before.part("handguard").unwrap().on);
    assert_eq!(new.mount, None);
    // The mount [0, 0, 0] is on [2, 12, 5] now.
    assert_eq!(new.point("rail").unwrap().position, [0.0, 20.0, 5.0]);
    let moved: Cells = light
        .into_iter()
        .map(|([x, y, z], color)| ([x, y + 6, z], color))
        .collect();
    assert!(cells(bench.session.editor().unwrap(), "light") == moved);

    bench.session.undo(Author::Agent, 1).unwrap();
    assert_eq!(*bench.project(), before);
}

#[test]
fn what_finds_no_point_is_left_off_and_comes_back_with_undo() {
    let mut bench = Bench::new();
    bench.long_handguard("other");
    bench.apply(json!([
        {"op": "set_pose", "name": "light out", "parts": {"light": {"move": [0, 3, 0]}}}
    ]));
    let before = bench.project().clone();
    let done = bench.apply(json!([
        {"op": "exchange_part", "part": "handguard", "file": "parts/long.voxed.json"}
    ]));
    assert_eq!(done.arrivals[0].left_off, ["light"]);
    assert!(bench.project().part("light").is_err());
    assert!(!bench.project().poses.contains_key("light out"));
    bench.session.undo(Author::Agent, 1).unwrap();
    assert_eq!(*bench.project(), before);
}

#[test]
fn colours_and_ids_that_clash_get_new_names() {
    let mut bench = Bench::new();
    let mount = json!({"point": "stock", "position": [2, 0, 4]});
    bench.part_file(
        "stock.voxed.json",
        mount,
        json!([
            {"op": "edit_color", "name": "steel", "color": "#123456"},
            {"op": "add_shape", "id": "frame", "kind": "box", "color": "steel", "at": [0, -6, 2], "size": [3, 6, 4]},
            {"op": "add_shape", "id": "frame-2", "kind": "box", "color": "bone", "at": [0, -8, 2], "size": [3, 2, 4]},
            {"op": "add_shape", "id": "arm", "kind": "box", "color": "wood", "at": [0, -9, 2], "size": [3, 1, 4]}
        ]),
    );
    let colors = bench.project().palette.colors.len();
    let change = json!([{"op": "exchange_part", "part": "stock", "file": "stock.voxed.json"}]);
    let done = bench.apply(change.clone());
    let arrival = &done.arrivals[0];
    // "arm" is free, as it was the old stock's.
    let ids = [("frame".to_owned(), "frame-3".to_owned())];
    assert_eq!(arrival.renamed_shapes, BTreeMap::from(ids));
    let names = [("steel".to_owned(), "steel-2".to_owned())];
    assert_eq!(arrival.renamed_colors, BTreeMap::from(names));
    let project = bench.project();
    // Only the one that clashes is new.
    assert_eq!(project.palette.colors.len(), colors + 1);
    let shape = project.shape("frame-3").unwrap();
    assert_eq!(shape.color.as_deref(), Some("steel-2"));
    let have = cells(bench.session.editor().unwrap(), "stock");
    assert_eq!(have[&[0, -1, 2]], [0x12, 0x34, 0x56]);

    // The same again changes nothing: its colour is there already.
    let once = bench.project().clone();
    bench.apply(change);
    assert_eq!(*bench.project(), once);
}

#[test]
fn a_saved_part_comes_back_as_it_was() {
    let mut bench = Bench::new();
    // Turned, and with its mount in the middle of a cell across.
    bench.apply(json!([
        {"op": "remove_part", "name": "light"},
        {"op": "set_point", "part": "handguard", "name": "rail", "position": [1, 14, 4.5], "turn": 270},
        {"op": "add_part", "name": "light", "on": {"part": "handguard", "point": "rail"}},
        {"op": "add_shape", "part": "light", "id": "lamp", "kind": "box", "color": "bone", "at": [-3, 14, 4], "size": [4, 6, 1]},
        {"op": "set_point", "part": "light", "name": "beam", "position": [-2, 20, 4.5], "turn": 90},
        {"op": "set_pose", "name": "out", "parts": {"light": {"turn": [10, 0, 20], "move": [0, 1, 0]}}}
    ]));
    let before = bench.project().clone();

    let saved = bench
        .session
        .save_part("light", "parts/light.voxed.json", false, false)
        .unwrap();
    assert_eq!(saved.parts, ["light"]);
    let light = bench.read("parts/light.voxed.json");
    let root = &light.parts[0];
    // Upright, as on top of a gun: it reaches up from its mount.
    let Mount { point, position } = root.mount.clone().unwrap();
    assert_eq!(point, "rail");
    let shape = &root.shapes[0].bounds();
    assert_eq!(shape.size(), [1, 6, 4]);
    assert_eq!(f64::from(shape.min[2]), position[2]);
    assert_eq!(f64::from(shape.min[0]) + 0.5, position[0]);
    assert_eq!(root.points[0].turn, 180);
    let used: Vec<_> = light.palette.names().collect();
    assert_eq!(used, ["bone"]);

    let back = json!([{"op": "exchange_part", "part": "light", "file": "parts/light.voxed.json"}]);
    let done = bench.apply(back);
    assert_eq!(done.arrivals[0].poses, ["out"]);
    let after = bench.project();
    assert_eq!(after.parts, before.parts);
    let (old, new) = (&before.poses["out"]["light"], &after.poses["out"]["light"]);
    for axis in 0..3 {
        assert!((old.turn[axis] - new.turn[axis]).abs() < 1e-4);
        assert_eq!(old.shift[axis], new.shift[axis]);
    }

    // With what sits on it.
    let saved = bench
        .session
        .save_part("handguard", "parts/front.voxed.json", true, false)
        .unwrap();
    assert_eq!(saved.parts, ["handguard", "light"]);
    // Only the part itself comes from there.
    let front =
        json!([{"op": "exchange_part", "part": "handguard", "file": "parts/front.voxed.json"}]);
    bench.apply(front);
    assert_eq!(bench.project().parts, before.parts);
    // Or the other one, by its name.
    let named = json!([{"op": "exchange_part", "part": "light", "file": "parts/front.voxed.json", "from_part": "light"}]);
    bench.apply(named);
    assert_eq!(bench.project().parts, before.parts);
}

#[test]
fn saving_a_part_replaces_nothing_unasked() {
    let bench = Bench::new();
    let save = |file: &str, overwrite| {
        let saved = bench.session.save_part("stock", file, false, overwrite);
        saved.map(|saved| saved.written.replaced)
    };
    assert!(!save("a.voxed.json", false).unwrap());
    assert!(save("a.voxed.json", false).unwrap());
    let other = editor().project().clone();
    bench.write("a.voxed.json", &other);
    let error = save("a.voxed.json", false).unwrap_err().message;
    assert!(error.contains("overwrite"), "{error}");
    assert!(save("a.voxed.json", true).unwrap());
    let error = save("gun.voxed.json", true).unwrap_err().message;
    assert!(error.contains("is open"), "{error}");
    assert!(save("../b.voxed.json", true).is_err());
    let missing = bench
        .session
        .save_part("scope", "b.voxed.json", false, false);
    assert!(missing.unwrap_err().message.contains("handguard"));
}

#[test]
fn a_picture_with_a_part_is_one_of_the_model_after_the_exchange() {
    let mut bench = Bench::new();
    bench.long_handguard("rail");
    let light = json!({"file": "gun.voxed.json", "from_part": "light"});
    let with = |value: Value| Look {
        with: serde_json::from_value(value).unwrap(),
        ..Look::default()
    };
    let plain = bench.picture(&Look::default());
    let before = bench.project().clone();
    let shown = bench.picture(&with(json!({"handguard": "parts/long.voxed.json"})));
    let without = bench.picture(&with(json!({"stock": null})));
    // By the point it sits on, and with a pose that is only about it.
    let folded = Look {
        pose: Some(json!("folded")),
        ..with(json!({"body/stock": null}))
    };
    assert!(bench.picture(&folded) == without);
    assert!(bench.picture(&with(json!({"muzzle": null}))) == plain);
    assert_eq!(*bench.project(), before);
    assert_eq!(bench.session.editor().unwrap().undo_steps(), 1);

    let hidden = Look {
        hide: vec!["stock".to_owned()],
        ..Look::default()
    };
    assert!(bench.picture(&hidden) == without);
    bench.apply(
        json!([{"op": "exchange_part", "part": "handguard", "file": "parts/long.voxed.json"}]),
    );
    assert!(bench.picture(&Look::default()) == shown);
    assert!(shown != plain);

    // A part on a point that only the new part has.
    bench.long_handguard("top");
    let options = PictureRequest::default().options().unwrap();
    let both = json!({"top": light, "handguard": "parts/long.voxed.json"});
    let done = bench.session.capture(&options, &with(both)).unwrap();
    assert_eq!(done.arrivals[0].left_off, ["light"]);
    assert_eq!(done.arrivals[1].part, "top");
    for (given, expected) in [
        (
            json!({"handguard": "parts/long.voxed.json", "light": light}),
            "left off",
        ),
        (json!({"scope": light}), "handguard/rail"),
        (json!({"stock": 3}), "null"),
        (json!({"stock": "../a.voxed.json"}), "outside"),
        (json!({"stock": "none.voxed.json"}), "there is no"),
    ] {
        let error = bench.session.capture(&options, &with(given)).err().unwrap();
        assert!(error.message.contains(expected), "{}", error.message);
    }
}

#[test]
fn mistakes_with_part_files_are_explained() {
    let mut bench = Bench::new();
    bench.long_handguard("rail");
    let seat = json!({"part": "body", "point": "front"});
    let exchange = |file: &str| json!([{"op": "exchange_part", "part": "stock", "file": file}]);
    for (change, expected) in [
        (exchange("../gun.voxed.json"), "outside the folder"),
        (exchange("gun.vox"), ".voxed.json"),
        // The gun's body does not say where it goes.
        (exchange("gun.voxed.json"), "mount"),
        (
            json!([{"op": "exchange_part", "part": "scope", "file": "gun.voxed.json"}]),
            "no part called",
        ),
        (
            json!([{"op": "exchange_part", "part": "stock", "file": "gun.voxed.json", "from_part": "scope"}]),
            "handguard",
        ),
        (
            json!([{"op": "add_part", "name": "stock", "on": seat, "file": "parts/long.voxed.json"}]),
            "already a part",
        ),
        (
            json!([{"op": "add_part", "name": "a", "on": {"part": "body", "point": "none"}, "file": "parts/long.voxed.json"}]),
            "no point called",
        ),
        (
            json!([{"op": "add_part", "name": "a", "on": seat, "from_part": "main"}]),
            "give that file",
        ),
        (
            json!([
                {"op": "remove_part", "name": "stock"},
                {"op": "add_part", "name": "a", "on": seat, "file": "none.voxed.json"}
            ]),
            "operation 2 of 2",
        ),
        (
            json!([
                {"op": "set_point", "name": "half", "position": [2, 0.5, 4]},
                {"op": "add_part", "name": "a", "on": {"part": "body", "point": "half"}, "file": "parts/long.voxed.json"}
            ]),
            "between voxels",
        ),
    ] {
        let error = bench.refused(change);
        assert!(error.contains(expected), "{expected}: {error}");
    }
    let unread = Operation::read(exchange("gun.voxed.json")[0].clone()).unwrap();
    assert!(bench.session.apply(Author::Agent, &[unread]).is_err());
}
