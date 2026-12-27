//! Meshes, and pictures compared with committed ones.
//!
//! After changing how things are drawn on purpose, look at new pictures made with
//! `VOXED_UPDATE_PICTURES=1 cargo test -p voxed-core --test drawing` before committing them.

mod common;

use std::path::Path;

use common::{everything, model};
use serde_json::json;
use voxed_core::editor::Editor;
use voxed_core::mesh::{mesh, to_buffers};
use voxed_core::posing::Placement;
use voxed_core::render::{Image, PictureRequest, Scene, Shot, picture};

#[test]
fn a_mesh_encloses_exactly_the_voxels() {
    let editor = everything();
    let mesh = mesh(&editor.built().parts[0].grid).unwrap();
    // Signed volume: right only if there are no holes and every face looks outwards.
    let six_times: i64 = mesh
        .quads
        .iter()
        .flat_map(|quad| {
            let [a, b, c, d] = quad.corners.map(|corner| corner.map(i64::from));
            [[a, b, c], [a, c, d]]
        })
        .map(|[a, b, c]| {
            a[0] * (b[1] * c[2] - b[2] * c[1])
                + a[1] * (b[2] * c[0] - b[0] * c[2])
                + a[2] * (b[0] * c[1] - b[1] * c[0])
        })
        .sum();
    assert_eq!(six_times, 6 * editor.built().parts[0].grid.count() as i64);
}

#[test]
fn a_plain_box_is_six_rectangles() {
    let editor = model(json!([
        {"op": "add_shape", "kind": "box", "color": "rust", "at": [0, 0, 0], "size": [9, 8, 7]}
    ]));
    assert_eq!(
        mesh(&editor.built().parts[0].grid)
            .unwrap()
            .triangle_count(),
        12
    );
}

fn draw(editor: &Editor, request: &PictureRequest) -> Image {
    let options = request.options().unwrap();
    picture(&scene(editor), &options).unwrap().image
}

fn scene(editor: &Editor) -> Scene<'_> {
    let meshes = editor.current().meshes().unwrap().iter();
    Scene {
        palette: &editor.project().palette,
        meshes: meshes.map(|mesh| (mesh, Placement::default())).collect(),
        points: Vec::new(),
    }
}

#[test]
fn pictures_match_the_committed_ones() {
    let sheet = PictureRequest {
        size: Some(512),
        ..PictureRequest::default()
    };
    let close = PictureRequest {
        yaw: Some(215.0),
        pitch: Some(-25.0),
        zoom: Some(1.5),
        look_at: Some([6.0, 9.0, 10.0]),
        size: Some(384),
        grid: true,
        ..PictureRequest::default()
    };
    compare("sheet", &draw(&everything(), &sheet));
    compare("close-up", &draw(&everything(), &close));
}

fn compare(name: &str, image: &Image) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("tests/pictures/{name}.png"));
    if std::env::var_os("VOXED_UPDATE_PICTURES").is_some() {
        std::fs::write(&path, image.to_png().unwrap()).unwrap();
        return;
    }
    let file = std::io::BufReader::new(std::fs::File::open(&path).unwrap());
    let mut reader = png::Decoder::new(file).read_info().unwrap();
    let mut known = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut known).unwrap();
    assert_eq!((info.width, info.height), (image.width, image.height));
    // Sines may differ in the last digit between machines, and so a few pixels on edges.
    let pixels = known.as_chunks::<3>().0.iter().zip(&image.pixels);
    let different = pixels
        .filter(|(a, b)| (0..3).any(|i| a[i].abs_diff(b[i]) > 3))
        .count();
    assert!(
        different * 1000 < image.pixels.len(),
        "{name}: {different} pixels differ; see the top of this file"
    );
}

#[test]
fn straight_views_show_the_right_sides() {
    // One coloured block at each end of each axis.
    let ends = [
        ("left", [0, 4, 4]),
        ("right", [8, 4, 4]),
        ("near", [4, 0, 4]),
        ("far", [4, 8, 4]),
        ("low", [4, 4, 0]),
        ("high", [4, 4, 8]),
    ];
    let mut operations = vec![
        json!({"op": "add_shape", "kind": "box", "color": "concrete",
        "at": [4, 4, 4], "size": [1, 1, 1]}),
    ];
    for (index, (name, cell)) in ends.iter().enumerate() {
        let color = format!("#{:02x}0000", 100 + index * 30);
        operations.push(json!({"op": "set_palette", "colors": [{"name": name, "color": color}]}));
        operations.push(json!({"op": "paint_voxels", "color": name, "cells": [cell]}));
    }
    let editor = model(json!(operations));
    // What is in the middle, then at the left, right, top and bottom.
    for (view, expected) in [
        (Shot::Front, ["near", "left", "right", "high", "low"]),
        (Shot::Back, ["far", "right", "left", "high", "low"]),
        (Shot::Right, ["right", "near", "far", "high", "low"]),
        (Shot::Left, ["left", "far", "near", "high", "low"]),
        (Shot::Top, ["high", "left", "right", "far", "near"]),
        (Shot::Bottom, ["low", "left", "right", "near", "far"]),
    ] {
        let request = PictureRequest {
            view: Some(view),
            size: Some(720),
            ..PictureRequest::default()
        };
        let image = draw(&editor, &request);
        let voxel = 720.0 * 0.8 / 9.0;
        for (name, (right, down)) in
            expected
                .iter()
                .zip([(0.0, 0.0), (-4.0, 0.0), (4.0, 0.0), (0.0, -4.0), (0.0, 4.0)])
        {
            let at = |offset: f64| (360.0 + offset * voxel) as usize;
            let [red, green, _] = image.pixels[at(down) * 720 + at(right)];
            assert_eq!(green, 0, "{view:?} shows {name}");
            // Undo the shading by comparing with every candidate.
            let end = ends.iter().position(|(end, _)| end == name).unwrap();
            let shade = match view {
                Shot::Front => 0.90,
                Shot::Back => 0.70,
                Shot::Right => 0.78,
                Shot::Left => 0.66,
                Shot::Top => 1.0,
                _ => 0.5,
            };
            let wanted = (100 + end * 30) as f64 * shade;
            assert!(
                (f64::from(red) - wanted).abs() <= 2.0,
                "{view:?} {name}: {red}"
            );
        }
    }
}

#[test]
fn a_model_that_is_all_surface_is_refused_rather_than_drawn() {
    let mut operations = vec![json!({"op": "add_shape", "kind": "box", "color": "rust",
        "at": [0, 0, 0], "size": [161, 161, 161]})];
    for axis in 0..3 {
        for slab in 0..80 {
            let (mut at, mut size) = ([0; 3], [161; 3]);
            at[axis] = slab * 2 + 1;
            size[axis] = 1;
            operations.push(json!({"op": "add_shape", "kind": "box", "mode": "cut",
                "at": at, "size": size}));
        }
    }
    let editor = model(json!(operations));
    assert_eq!(editor.built().parts[0].grid.count(), 81 * 81 * 81);
    let error = mesh(&editor.built().parts[0].grid).unwrap_err();
    assert!(error.message.contains("rectangles"), "{error}");
}

#[test]
fn picture_settings_are_checked() {
    let editor = everything();
    let refuse = |request: PictureRequest| {
        let options = request.options();
        let drawn = options.and_then(|options| picture(&scene(&editor), &options));
        assert!(drawn.is_err());
    };
    let request = PictureRequest::default;
    refuse(PictureRequest {
        size: Some(100_000),
        ..request()
    });
    refuse(PictureRequest {
        size: Some(0),
        ..request()
    });
    refuse(PictureRequest {
        zoom: Some(0.0),
        ..request()
    });
    refuse(PictureRequest {
        pitch: Some(91.0),
        ..request()
    });
    refuse(PictureRequest {
        view: Some(Shot::Top),
        yaw: Some(1.0),
        ..request()
    });
}

#[test]
fn buffers_have_the_promised_layout() {
    let editor = model(json!([
        {"op": "add_shape", "kind": "box", "color": "hazard-yellow", "at": [2, 3, 4], "size": [1, 1, 1]}
    ]));
    let meshes = editor.current().meshes().unwrap();
    let bytes = to_buffers(meshes, &editor.project().palette);
    let word = |at: usize| u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap());
    assert_eq!((word(0), word(4)), (24, 36));
    assert_eq!(word(8), 1);
    assert_eq!(bytes.len(), 12 + 24 * 16 + 36 * 4 + 4);
    // One part, which has all the triangles.
    assert_eq!(word(bytes.len() - 4), 36);
    // The first face looks towards +x, so it lies at x = 3.
    assert_eq!(f32::from_bits(word(12)), 3.0);
    // The top, in full light, has the palette's own colour.
    assert_eq!(bytes[12 + 24 * 12 + 16 * 4..][..4], [0xd9, 0xa4, 0x1a, 255]);
    assert!((0..36).all(|i| word(12 + 24 * 16 + i * 4) < 24));
}
