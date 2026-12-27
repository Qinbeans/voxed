//! Exported files, read back by the game's own reader.

mod common;

/// An unchanged copy of `dungeon_and_friends/rust/src/voxel/model.rs`. Copy it again when that
/// file changes; do not edit it here.
#[allow(dead_code, clippy::all)]
#[path = "game_reader/model.rs"]
mod game;

use common::{everything, model};
use serde_json::json;
use voxed_core::export::to_vox;

#[test]
fn the_game_reads_back_every_voxel_and_colour() {
    let editor = everything();
    let palette = &editor.project().palette;
    let vox = to_vox(&editor.built().parts[0].grid, palette).unwrap();
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("model.vox");
    std::fs::write(&path, &vox.bytes).unwrap();

    let models = game::VoxelModel::read_all(&path).unwrap();
    assert_eq!(models.len(), 1);
    let read = &models[0];
    assert_eq!(<[i32; 3]>::from(read.size), vox.model.size);
    let ours: Vec<_> = editor.built().parts[0].grid.filled().collect();
    let theirs: Vec<_> = read
        .cells()
        .map(|((x, y, z), color)| {
            let [dx, dy, dz] = vox.model.offset;
            ([x + dx, y + dy, z + dz], color)
        })
        .collect();
    assert_eq!(theirs, ours);
    assert_eq!(read.palette.len(), palette.colors.len());
    for (index, rgba) in &read.palette {
        let [r, g, b] = palette.rgb(*index);
        assert_eq!(*rgba, [r, g, b, 255]);
    }

    // The game's writer makes the same file, byte for byte.
    let again = folder.path().join("again.vox");
    read.write(&again).unwrap();
    assert_eq!(std::fs::read(&again).unwrap(), vox.bytes);
}

#[test]
fn the_largest_model_and_pure_black_survive() {
    let editor = model(json!([
        {"op": "set_palette", "colors": [{"name": "black", "color": "#000000"}]},
        {"op": "paint_voxels", "color": "black", "cells": [[-127, -127, -127], [127, 127, 127]]}
    ]));
    let vox = to_vox(&editor.built().parts[0].grid, &editor.project().palette).unwrap();
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("model.vox");
    std::fs::write(&path, &vox.bytes).unwrap();
    let read = game::VoxelModel::read(&path).unwrap();
    assert_eq!(read.size, (255, 255, 255));
    let color = read.get(254, 254, 254);
    assert_eq!(read.palette[&color], [0, 0, 0, 255]);
}

#[test]
fn an_empty_model_is_not_exported() {
    let editor = common::editor();
    assert!(to_vox(&editor.built().parts[0].grid, &editor.project().palette).is_err());
}
