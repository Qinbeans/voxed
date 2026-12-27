//! The commands a person or a build script runs.

use std::path::Path;
use std::process::{Command, Output};

const PROJECT: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../voxed-core/tests/projects/version-1.voxed.json"
);

fn voxed(folder: &Path, arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_voxed"))
        .current_dir(folder)
        .args(arguments)
        .output()
        .unwrap()
}

#[test]
fn projects_are_described_drawn_and_exported() {
    let folder = tempfile::tempdir().unwrap();
    let described = voxed(folder.path(), &["describe", PROJECT]);
    let about: serde_json::Value = serde_json::from_slice(&described.stdout).unwrap();
    assert_eq!(about["model"]["shapes"], 8);
    for arguments in [
        ["capture", PROJECT, "a.png", "--view=three-quarter"],
        ["capture", PROJECT, "b.png", "--yaw=-20"],
        ["capture", PROJECT, "c.png", "--part=main"],
        ["export", PROJECT, "a.vox", ""],
        ["export", PROJECT, "b.vox", "--part=main"],
    ] {
        let arguments = arguments.map(str::trim);
        let used = arguments.iter().filter(|argument| !argument.is_empty());
        let done = voxed(folder.path(), &used.copied().collect::<Vec<_>>());
        assert!(
            done.status.success(),
            "{}",
            String::from_utf8_lossy(&done.stderr)
        );
        assert!(folder.path().join(arguments[2]).exists());
    }
}

#[test]
fn parts_are_listed() {
    let folder = tempfile::tempdir().unwrap();
    let listed = voxed(folder.path(), &["parts", PROJECT]);
    let about: serde_json::Value = serde_json::from_slice(&listed.stdout).unwrap();
    assert_eq!(about["parts"][0]["name"], "main");
    assert_eq!(about["parts"][0]["overlaps"], 0);
    let listed = voxed(folder.path(), &["parts", PROJECT, "--details"]);
    let about: serde_json::Value = serde_json::from_slice(&listed.stdout).unwrap();
    assert_eq!(about["overlaps"], serde_json::json!([]));
    assert_eq!(about["parts"][0]["shapes"], 8);
}

#[test]
fn a_project_is_checked() {
    let folder = tempfile::tempdir().unwrap();
    let checked = voxed(folder.path(), &["check", PROJECT, "--voxel-metres=0.03"]);
    let about: serde_json::Value = serde_json::from_slice(&checked.stdout).unwrap();
    assert_eq!(about["voxel_metres"], 0.03);
    assert!(about["voxels"].as_u64().unwrap() > 0);
    assert!(about["triangles"].as_u64().unwrap() > 0);
    let part = voxed(folder.path(), &["check", PROJECT, "--part=nothing"]);
    assert_eq!(part.status.code(), Some(1));
}

#[test]
fn a_part_can_be_saved() {
    let folder = tempfile::tempdir().unwrap();
    let project = folder.path().join("a.voxed.json");
    std::fs::copy(PROJECT, &project).unwrap();
    let arguments = ["save-part", "a.voxed.json", "main", "b.voxed.json"];
    assert!(voxed(folder.path(), &arguments).status.success());
    let shown = [
        "capture",
        "a.voxed.json",
        "c.png",
        "--with=main=b.voxed.json",
    ];
    let shown = voxed(folder.path(), &shown);
    let error = String::from_utf8_lossy(&shown.stderr);
    assert!(shown.status.success(), "{error}");
}

#[test]
fn failures_are_told_apart_by_exit_code() {
    let folder = tempfile::tempdir().unwrap();
    let missing = voxed(folder.path(), &["describe", "missing.voxed.json"]);
    assert_eq!(missing.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&missing.stderr).contains("missing.voxed.json"));
    assert_eq!(voxed(folder.path(), &["draw"]).status.code(), Some(2));
}
