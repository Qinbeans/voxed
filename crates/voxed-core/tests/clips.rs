//! Clips: parts moving over time, how they are sampled, shown and kept.

mod common;

use std::fs;

use common::{gun, operations};
use serde_json::{Value, json};
use voxed_core::document::{Project, Stand, Track};
use voxed_core::editor::Author;
use voxed_core::files::{from_text, to_text};
use voxed_core::posing::{Watched, placements, turned_track};
use voxed_core::render::{Image, PictureRequest, Shot};
use voxed_core::session::{Look, Session};

struct Bench {
    folder: tempfile::TempDir,
    session: Session,
}

fn reload() -> Value {
    json!({
        "op": "set_clip", "name": "reload", "duration": 1.0,
        "tracks": {
            "light": [
                {"at": 0.75, "move": [0, 0, 0]},
                {"at": 0, "then": "ease_in"},
                {"at": 0.25, "move": [0, 0, -8], "then": "hold"},
                {"at": 0.5, "move": [0, 4, -8]}
            ],
            "stock": [{"at": 0.2}, {"at": 0.6, "turn": [0, 0, 180]}]
        },
        "markers": [{"name": "in", "at": 0.75}, {"name": "out", "at": 0.25}]
    })
}

impl Bench {
    fn new() -> Self {
        let folder = tempfile::tempdir().unwrap();
        let mut session = Session::new(folder.path()).unwrap();
        session
            .create("gun.voxed.json", None, false, false)
            .unwrap();
        let mut bench = Self { folder, session };
        bench.apply(gun());
        bench.apply(json!([reload()]));
        bench
    }

    fn try_apply(&mut self, value: Value) -> Result<(), String> {
        let mut operations = operations(value);
        let done = self.session.load(&mut operations);
        done.and_then(|()| self.session.apply(Author::Agent, &operations).map(|_| ()))
            .map_err(|error| error.message)
    }

    fn apply(&mut self, value: Value) {
        self.try_apply(value).unwrap();
    }

    fn project(&self) -> &Project {
        self.session.editor().unwrap().project()
    }

    fn stand(&self, part: &str, at: f64) -> Stand {
        self.project().clips["reload"].pose(at)[part]
    }

    fn picture(&self, request: &PictureRequest, look: &Look) -> Image {
        self.session.capture(request, look).unwrap().picture.image
    }
}

#[test]
fn a_clip_goes_from_key_to_key() {
    let bench = Bench::new();
    let light = |at| bench.stand("light", at).shift;
    assert_eq!(light(0.0), [0.0, 0.0, 0.0]);
    // Slowly at first: a quarter of the way in half the time.
    assert_eq!(light(0.125), [0.0, 0.0, -2.0]);
    assert_eq!(light(0.25), [0.0, 0.0, -8.0]);
    assert_eq!(light(0.499), [0.0, 0.0, -8.0]);
    assert_eq!(light(0.5), [0.0, 4.0, -8.0]);
    assert_eq!(light(0.625), [0.0, 2.0, -4.0]);
    assert_eq!(light(1.0), [0.0, 0.0, 0.0]);
    let stock = |at| bench.stand("stock", at).turn;
    assert_eq!(stock(0.1), [0.0; 3]);
    assert!((stock(0.4)[2] - 90.0).abs() < 1e-9);
    assert_eq!(stock(0.9), [0.0, 0.0, 180.0]);

    // In order, whatever the order they came in, and kept in the file.
    let clip = &bench.project().clips["reload"];
    let names: Vec<_> = clip.markers.iter().map(|m| m.name.as_str()).collect();
    assert_eq!(names, ["out", "in"]);
    let text = to_text(bench.project()).unwrap();
    assert_eq!(from_text(&text).unwrap(), *bench.project());
    let later = text.replacen("\"at\": 0.25", "\"at\": 0.55", 1);
    assert!(from_text(&later).unwrap_err().message.contains("forward"));
}

#[test]
fn mistakes_in_clips_are_explained() {
    let mut bench = Bench::new();
    let with = |change: &dyn Fn(&mut Value)| {
        let mut clip = reload();
        change(&mut clip);
        json!([clip])
    };
    for (clip, expected) in [
        (with(&|c| c["duration"] = json!(0)), "more than 0"),
        (with(&|c| c["duration"] = json!(61)), "at most 60"),
        (with(&|c| c["duration"] = json!(0.5)), "from 0 to 0.5"),
        (with(&|c| c["tracks"] = json!({})), "tracks is empty"),
        (
            with(&|c| c["tracks"]["scope"] = json!([{"at": 0}])),
            "handguard",
        ),
        (with(&|c| c["tracks"]["stock"] = json!([])), "no keys"),
        (
            with(&|c| c["tracks"]["stock"][1]["at"] = json!(0.2)),
            "another moment",
        ),
        (
            with(&|c| c["tracks"]["stock"][1]["turn"] = json!([0, 0, 999])),
            "key 2",
        ),
        (
            with(&|c| c["markers"][0]["at"] = json!(-1)),
            "marker \"in\"",
        ),
    ] {
        let before = bench.project().clone();
        let error = bench.try_apply(clip).unwrap_err();
        assert!(error.contains(expected), "{expected}: {error}");
        assert_eq!(*bench.project(), before);
    }
    let error = bench.try_apply(json!([{"op": "remove_clip", "name": "fire"}]));
    assert!(error.unwrap_err().contains("reload"));
    bench.apply(json!([{"op": "remove_clip", "name": "reload"}]));
    assert!(bench.project().clips.is_empty());
    bench.session.undo(Author::Agent, 1).unwrap();
    assert!(bench.project().clips.contains_key("reload"));
}

#[test]
fn a_moment_of_a_clip_looks_like_that_pose() {
    let bench = Bench::new();
    let pose = json!({"light": {"move": [0, 0, -8]}, "stock": {"turn": [0, 0, 22.5]}});
    let posed = Look {
        pose: Some(pose),
        ..Look::default()
    };
    let moment = Look {
        clip: Some("reload".to_owned()),
        at: Some(0.25),
        ..Look::default()
    };
    let sheet = PictureRequest::default();
    assert!(bench.picture(&sheet, &posed) == bench.picture(&sheet, &moment));

    let parts = bench.session.parts(None, Some(("reload", 0.9))).unwrap();
    let folded = bench.session.parts(Some(&json!("folded")), None).unwrap();
    assert_eq!(parts.size, folded.size);
    assert!(bench.session.parts(None, Some(("reload", 1.1))).is_err());

    // A clip has the last word on its own parts, and a pose on the others.
    let both = Look {
        pose: Some(json!({"handguard": {"move": [0, 3, 0]}, "light": {"move": [9, 9, 9]}})),
        ..moment.clone()
    };
    let same = Look {
        pose: Some(json!({
            "handguard": {"move": [0, 3, 0]},
            "light": {"move": [0, 0, -8]},
            "stock": {"turn": [0, 0, 22.5]}
        })),
        ..Look::default()
    };
    assert!(bench.picture(&sheet, &both) == bench.picture(&sheet, &same));
}

#[test]
fn a_strip_shows_moments_in_one_place() {
    let bench = Bench::new();
    let strip = |times: &[f64]| Look {
        clip: Some("reload".to_owned()),
        times: times.to_vec(),
        ..Look::default()
    };
    let request = PictureRequest {
        size: Some(1600),
        ..PictureRequest::default()
    };
    let whole = bench.session.capture(&request, &strip(&[])).unwrap();
    let titles: Vec<_> = whole.picture.panels.iter().map(|p| &p.title).collect();
    assert_eq!(titles.len(), 8);
    assert_eq!(
        (titles[0].as_str(), titles[7].as_str()),
        ("0.00 S", "1.00 S")
    );
    let image = &whole.picture.image;
    // Four beside each other, and no higher than a gun needs.
    assert_eq!(image.width, 1600);
    assert!(image.height < 2 * 400, "{}", image.height);

    // The body does not move, so below the text only what moves is different.
    let two = bench.picture(&request, &strip(&[0.0, 0.25]));
    let half = two.width / 2;
    let pixel = |x: u32, y: u32| two.pixels[(y * two.width + x) as usize];
    let same = |x: u32| (60..two.height).all(|y| pixel(x, y) == pixel(half + x, y));
    let still = (100..half).filter(|x| same(*x)).count();
    assert!(
        still > half as usize / 3 && !(100..half).all(same),
        "{still}"
    );

    let sheet = PictureRequest {
        view: Some(Shot::Sheet),
        ..PictureRequest::default()
    };
    let no_clip = Look {
        times: vec![0.5],
        ..Look::default()
    };
    for (request, look, expected) in [
        (&sheet, strip(&[]), "one side"),
        (&request, strip(&[2.0]), "from 0 to 1"),
        (&request, strip(&[0.0; 25]), "at most 24"),
        (&request, no_clip, "give clip"),
    ] {
        let error = bench.session.capture(request, &look).err().unwrap();
        assert!(error.message.contains(expected), "{}", error.message);
    }
}

#[test]
fn clips_follow_their_parts() {
    let mut bench = Bench::new();
    bench.apply(json!([{"op": "edit_part", "name": "light", "new_name": "lamp"}]));
    assert_eq!(bench.stand("lamp", 0.25).shift, [0.0, 0.0, -8.0]);
    // What was down is to the left when the part is turned with its top to the right.
    bench.apply(json!([
        {"op": "set_point", "part": "handguard", "name": "rail", "position": [0, 14, 5], "turn": 90}
    ]));
    assert_eq!(bench.stand("lamp", 0.25).shift, [-8.0, 0.0, 0.0]);

    // Saved with the part, upright again, and brought back by it.
    bench
        .session
        .save_part("lamp", "lamp.voxed.json", false, false)
        .unwrap();
    let text = fs::read_to_string(bench.folder.path().join("lamp.voxed.json")).unwrap();
    let saved = from_text(&text).unwrap();
    let tracks = &saved.clips["reload"].tracks;
    assert_eq!(tracks.len(), 1);
    assert_eq!(tracks["lamp"][1].shift, [0.0, 0.0, -8.0]);

    // Into a clip that takes twice as long, at twice the pace.
    let mut longer = reload();
    longer["duration"] = json!(2);
    longer["tracks"] = json!({"stock": [{"at": 0}]});
    bench.apply(json!([
        longer,
        {"op": "exchange_part", "part": "lamp", "file": "lamp.voxed.json"}
    ]));
    assert_eq!(bench.stand("lamp", 0.5).shift, [-8.0, 0.0, 0.0]);
    assert_eq!(bench.project().clips["reload"].tracks.len(), 2);

    bench.apply(json!([{"op": "remove_part", "name": "lamp"}]));
    assert_eq!(bench.project().clips["reload"].tracks.len(), 1);
    bench.apply(json!([{"op": "remove_part", "name": "stock"}]));
    assert!(bench.project().clips.is_empty());
}

#[test]
fn turned_tracks_do_not_spin() {
    let bench = Bench::new();
    // About several axes, past the place where the angles of a turn change their signs.
    let turns = [
        [0, 0, 0],
        [40, 60, 10],
        [60, 80, 20],
        [100, 85, 30],
        [150, 60, 40],
    ];
    let keys = turns.iter().enumerate();
    let keys: Vec<Value> = keys
        .map(|(n, turn)| json!({"at": n, "turn": turn}))
        .collect();
    let mut track: Track = serde_json::from_value(json!(keys)).unwrap();
    turned_track(&mut track, 1);
    let mut project = bench.project().clone();
    let light = project.part_index("light").unwrap();
    // About the origin, so that only the turns matter.
    project.parts[light].joint = Some([0.0; 3]);
    let quarter = |[x, y, z]: [f64; 3]| [z, y, -x];
    let mut before = track[0].turn;
    for (key, turn) in track.iter().zip(turns) {
        let place = |turn| {
            let stand = Stand {
                turn,
                shift: [0.0; 3],
            };
            let pose = [("light".to_owned(), stand)].into();
            placements(&project, &pose).unwrap()[light]
        };
        let (old, new) = (place(turn.map(f64::from)), place(key.turn));
        let at = [3.0, -5.0, 7.0];
        let (one, other) = (quarter(old.position(at)), new.position(quarter(at)));
        assert!((0..3).all(|i| (one[i] - other[i]).abs() < 1e-4));
        assert!(
            (0..3).all(|i| (key.turn[i] - before[i]).abs() < 180.0),
            "{track:?}"
        );
        before = key.turn;
    }
}

#[test]
fn a_player_gets_twelve_poses_a_second() {
    let mut bench = Bench::new();
    let clip = Watched::Clip("reload".to_owned());
    let motion = bench.session.motion(&clip).unwrap();
    assert_eq!(motion.frames.len(), 13);
    assert_eq!((motion.frames[3].at, motion.frames[12].at), (0.25, 1.0));
    let light = bench.project().part_index("light").unwrap();
    let down = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, -8.0];
    assert_eq!(motion.frames[3].parts[light], down);
    assert_eq!(motion.frames[3].parts.len(), 4);
    // The light starts at z = 4.
    assert!(motion.bounds.unwrap().min[2] <= -4);

    let mut looping = reload();
    looping["loop"] = json!(true);
    bench.apply(json!([looping]));
    assert_eq!(bench.session.motion(&clip).unwrap().frames.len(), 12);
    let folded = Watched::Pose("folded".to_owned());
    assert_eq!(bench.session.motion(&folded).unwrap().frames.len(), 1);
    assert!(
        bench
            .session
            .motion(&Watched::Clip("x".to_owned()))
            .is_err()
    );
}
