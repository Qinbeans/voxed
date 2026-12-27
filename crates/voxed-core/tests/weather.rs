//! Wear mixed into a shape's colour.

mod common;

use common::{model, operations};
use serde_json::{Value, json};
use voxed_core::editor::{Author, Editor};
use voxed_core::shapes::Weather;

/// A box of steel, 20 voxels on each side, with this weather.
fn weathered(weather: Value) -> Editor {
    model(json!([
        {"op": "add_shape", "id": "box", "kind": "box", "color": "steel", "at": [0, 0, 0],
         "size": [20, 20, 20], "weather": weather}
    ]))
}

/// How many voxels have the colour.
fn count(editor: &Editor, name: &str) -> usize {
    let color = editor.project().palette.index(name).unwrap();
    let grid = &editor.current().built.parts[0].grid;
    grid.filled().filter(|(_, found)| *found == color).count()
}

fn voxels(editor: &Editor) -> Vec<([i32; 3], u8)> {
    editor.current().built.parts[0].grid.filled().collect()
}

#[test]
fn a_seed_always_gives_the_same_pattern() {
    let weather = json!({"colors": ["rust", "rust-dark"], "amount": 0.3, "seed": 7});
    let one = weathered(weather.clone());
    assert_eq!(voxels(&one), voxels(&weathered(weather)));
    let other = weathered(json!({"colors": ["rust", "rust-dark"], "amount": 0.3, "seed": 8}));
    assert_ne!(voxels(&one), voxels(&other));
    // Near enough the share asked for, split between the two.
    let (rust, dark) = (count(&one, "rust"), count(&one, "rust-dark"));
    assert!((2100..2700).contains(&(rust + dark)), "{rust} {dark}");
    assert!(rust > 1000 && dark > 1000, "{rust} {dark}");
    assert_eq!(count(&one, "steel"), 8000 - rust - dark);
}

#[test]
fn the_pattern_is_fixed_across_versions() {
    let weather = Weather {
        colors: vec!["rust".to_owned()],
        seed: 3,
        ..Weather::default()
    };
    let worn: Vec<i32> = (0..40)
        .filter(|x| weather.pick([*x, 0, 0]).is_some())
        .collect();
    assert_eq!(worn, [7, 12, 13, 21, 27, 28, 32, 33, 34, 38]);
}

#[test]
fn none_and_all_and_patches() {
    let none = weathered(json!({"colors": ["rust"], "amount": 0}));
    assert_eq!(count(&none, "rust"), 0);
    let all = weathered(json!({"colors": ["rust"], "amount": 1}));
    assert_eq!(count(&all, "rust"), 8000);
    let patches = weathered(json!({"colors": ["rust"], "grain": 4}));
    let grid = &patches.current().built.parts[0].grid;
    for (cell, color) in grid.filled() {
        assert_eq!(color, grid.get(cell.map(|n| n / 4 * 4)));
    }
}

#[test]
fn a_shape_is_split_without_changing_the_pattern() {
    let mut editor = weathered(json!({"colors": ["rust"], "seed": 2}));
    let before = voxels(&editor);
    let split = json!([{"op": "split_shape", "id": "box", "axis": "y", "at": 7, "new_id": "end"}]);
    editor.apply(Author::Person, &operations(split)).unwrap();
    assert_eq!(voxels(&editor), before);
}

#[test]
fn renaming_a_colour_and_taking_weather_off() {
    let mut editor = weathered(json!({"colors": ["rust"]}));
    let before = voxels(&editor);
    let rename = json!([{"op": "edit_color", "name": "rust", "new_name": "dirt"}]);
    editor.apply(Author::Person, &operations(rename)).unwrap();
    assert_eq!(voxels(&editor), before);
    // A colour that only weather uses is in use.
    let replace = json!([{"op": "set_palette", "replace": true,
        "colors": [{"name": "steel", "color": "#777777"}]}]);
    let error = editor.apply(Author::Person, &operations(replace));
    assert!(error.unwrap_err().to_string().contains("dirt"));
    let off = json!([{"op": "edit_shape", "id": "box", "weather": {}}]);
    editor.apply(Author::Person, &operations(off)).unwrap();
    assert_eq!(count(&editor, "steel"), 8000);
}

#[test]
fn mistakes_are_refused() {
    let mut editor = weathered(json!({}));
    for (weather, mode, expected) in [
        (json!({"colors": ["gold"]}), "add", "gold"),
        (json!({"colors": ["rust"], "amount": 2}), "add", "amount"),
        (json!({"colors": ["rust"], "grain": 0}), "add", "grain"),
        (json!({"colors": ["rust"]}), "cut", "cuts"),
    ] {
        let color = (mode == "add").then_some("steel");
        let mut add = json!({"op": "add_shape", "kind": "box", "mode": mode, "at": [0, 0, 0],
            "size": [1, 1, 1], "weather": weather});
        if let Some(color) = color {
            add["color"] = color.into();
        }
        let error = editor.apply(Author::Person, &operations(json!([add])));
        let error = error.unwrap_err().to_string();
        assert!(error.contains(expected), "{error}");
    }
}
