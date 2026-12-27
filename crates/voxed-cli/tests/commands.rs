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
    assert_eq!(about["overlaps"], serde_json::json!([]));
}

#[test]
fn failures_are_told_apart_by_exit_code() {
    let folder = tempfile::tempdir().unwrap();
    let missing = voxed(folder.path(), &["describe", "missing.voxed.json"]);
    assert_eq!(missing.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&missing.stderr).contains("missing.voxed.json"));
    assert_eq!(voxed(folder.path(), &["draw"]).status.code(), Some(2));
}
