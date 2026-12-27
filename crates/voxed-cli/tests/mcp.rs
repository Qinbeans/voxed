//! The real `voxed mcp`, driven over stdio the way an agent does.

use std::io::{BufRead as _, BufReader, Cursor, Write as _};
use std::path::Path;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use base64::Engine as _;
use serde_json::{Value, json};

struct Server {
    child: Child,
    input: Option<ChildStdin>,
    output: BufReader<ChildStdout>,
    last_id: u64,
}

impl Server {
    fn start(root: &Path) -> Self {
        let mut child = Command::new(env!("CARGO_BIN_EXE_voxed"))
            .args(["mcp", "--root"])
            .arg(root)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut server = Self {
            input: child.stdin.take(),
            output: BufReader::new(child.stdout.take().unwrap()),
            child,
            last_id: 0,
        };
        let hello = json!({"protocolVersion": "2025-06-18", "capabilities": {},
            "clientInfo": {"name": "test", "version": "0"}});
        let info = server.request("initialize", hello);
        assert_eq!(info["serverInfo"]["name"], "voxed");
        server.send(&json!({"jsonrpc": "2.0", "method": "notifications/initialized"}));
        server
    }

    fn send(&mut self, message: &Value) {
        writeln!(self.input.as_mut().unwrap(), "{message}").unwrap();
    }

    fn request(&mut self, method: &str, params: Value) -> Value {
        self.last_id += 1;
        let id = self.last_id;
        self.send(&json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}));
        let mut line = String::new();
        self.output.read_line(&mut line).unwrap();
        // Everything on stdout is the protocol, so the next line must be the answer.
        let answer: Value = serde_json::from_str(&line).unwrap();
        assert_eq!(answer["id"], id, "{answer}");
        answer["result"].clone()
    }

    fn call(&mut self, tool: &str, arguments: Value) -> Value {
        let result = self.request("tools/call", json!({"name": tool, "arguments": arguments}));
        assert_ne!(result["isError"], true, "{tool}: {result}");
        result
    }

    fn ok(&mut self, tool: &str, arguments: Value) -> Value {
        self.call(tool, arguments)["structuredContent"].clone()
    }

    fn error(&mut self, tool: &str, arguments: Value) -> String {
        let result = self.request("tools/call", json!({"name": tool, "arguments": arguments}));
        assert_eq!(result["isError"], true, "{tool} should fail: {result}");
        result["content"][0]["text"].as_str().unwrap().to_owned()
    }

    /// Hang up, and expect a clean end.
    fn stop(mut self) {
        self.input.take();
        assert!(self.child.wait().unwrap().success());
    }
}

#[test]
fn an_agent_makes_a_crate_from_start_to_finish() {
    let folder = tempfile::tempdir().unwrap();
    let mut server = Server::start(folder.path());
    let made = server.ok("create_project", json!({"file": "models/crate.voxed.json"}));
    assert_eq!(made["name"], "crate");
    let added = server.ok(
        "add_shape",
        json!({"id": "planks", "kind": "box", "color": "wood", "at": [0, 0, 0], "size": [16, 16, 16]}),
    );
    assert_eq!(added["model"]["voxels"], 4096);
    let batch = server.ok(
        "batch",
        json!({"operations": [
            {"op": "add_shape", "id": "lid", "kind": "box", "color": "wood-light", "at": [0, 0, 16], "size": [16, 16, 2]},
            {"op": "add_shape", "id": "seam", "kind": "box", "mode": "cut", "at": [0, 0, 8], "size": [16, 1, 1], "mirror": {"y": 8}},
            {"op": "add_shape", "id": "far", "kind": "box", "mode": "cut", "at": [90, 0, 0], "size": [1, 1, 1]}
        ]}),
    );
    assert_eq!(batch["model"]["voxels"], 4096 + 512 - 32);
    assert!(batch["shapes"][2]["warning"].is_string(), "{batch}");
    server.ok("edit_shape", json!({"id": "lid", "size": [16, 16, 3]}));
    server.ok("save_project", json!({}));

    let shot = server.call("capture", json!({"file": "crate.png", "size": 256}));
    assert_eq!(shot["content"][0]["mimeType"], "image/png");
    let png = base64::engine::general_purpose::STANDARD
        .decode(shot["content"][0]["data"].as_str().unwrap())
        .unwrap();
    assert_eq!(std::fs::read(folder.path().join("crate.png")).unwrap(), png);
    let picture = png::Decoder::new(Cursor::new(png)).read_info().unwrap();
    assert_eq!((picture.info().width, picture.info().height), (256, 256));

    let undone = server.ok("undo", json!({}));
    assert_eq!(undone["steps"], json!(["edit_shape"]));
    assert_eq!(undone["model"]["size"], json!([16, 16, 18]));
    assert!(
        server
            .error("open_project", json!({"file": "models/crate.voxed.json"}))
            .contains("unsaved")
    );
    server.ok(
        "open_project",
        json!({"file": "models/crate.voxed.json", "discard": true}),
    );
    assert_eq!(
        server.ok("describe_project", json!({}))["model"]["size"],
        json!([16, 16, 19])
    );
    assert_eq!(
        server.ok("list_shapes", json!({}))["shapes"][1]["size"],
        json!([16, 16, 3])
    );

    let export = server.ok("export", json!({"file": "out/crate.vox"}));
    assert_eq!(export["size"], json!([16, 16, 19]));
    assert!(folder.path().join("out/crate.vox").exists());
    server.stop();
}

#[test]
fn mistakes_are_explained_and_change_nothing() {
    let folder = tempfile::tempdir().unwrap();
    let mut server = Server::start(folder.path());
    assert!(
        server
            .error("list_shapes", json!({}))
            .contains("create_project")
    );
    assert!(
        server
            .error("create_project", json!({"file": "../a.voxed.json"}))
            .contains("OUTSIDE_FOLDER")
    );
    assert!(
        server
            .error("create_project", json!({"file": "a.json"}))
            .contains(".voxed.json")
    );
    server.ok("create_project", json!({"file": "a.voxed.json"}));
    assert!(server.error("capture", json!({})).contains("no voxels"));
    assert!(
        server
            .error("export", json!({"file": "a.vox"}))
            .contains("no voxels")
    );
    for (arguments, expected) in [
        (json!({"kind": "torus"}), "`sphere`"),
        (json!({"kind": "box", "colour": "rust"}), "`color`"),
        (
            json!({"kind": "box", "color": "rust"}),
            "missing: at and size",
        ),
        (
            json!({"kind": "box", "color": "rust", "at": [0, 0, 0], "size": [1, 1]}),
            "`size`: invalid length 2",
        ),
        (
            json!({"kind": "box", "color": "red", "at": [0, 0, 0], "size": [1, 1, 1]}),
            "blood-red",
        ),
        (
            json!({"kind": "box", "color": "rust", "at": [0, 0, 0], "size": [999, 1, 1]}),
            "1 to 255",
        ),
    ] {
        let error = server.error("add_shape", arguments);
        assert!(error.contains(expected), "{error}");
    }
    let error = server.error(
        "batch",
        json!({"operations": [
            {"op": "paint_voxels", "color": "rust", "cells": [[0, 0, 0]]},
            {"op": "erase_voxels", "cell": [[0, 0, 0]]}
        ]}),
    );
    assert!(
        error.contains("operation 2 of 2") && error.contains("`cells`"),
        "{error}"
    );
    assert_eq!(
        server.ok("describe_project", json!({}))["model"]["shapes"],
        0
    );
    server.stop();
}

#[test]
fn an_agent_divides_a_model_and_folds_it() {
    let folder = tempfile::tempdir().unwrap();
    let mut server = Server::start(folder.path());
    server.ok("create_project", json!({"file": "gun.voxed.json"}));
    server.ok(
        "add_shape",
        json!({"id": "bar", "kind": "box", "color": "steel", "at": [0, -10, 0], "size": [3, 22, 4]}),
    );
    server.ok("set_point", json!({"name": "stock", "position": [3, 0, 2]}));
    server.ok(
        "add_part",
        json!({"name": "stock", "on": {"part": "main", "point": "stock"}}),
    );
    server.ok(
        "split_shape",
        json!({"id": "bar", "axis": "y", "at": 0, "new_id": "body"}),
    );
    let moved = server.ok("move_shapes", json!({"ids": ["ba*"], "to": "stock"}));
    assert_eq!(moved["moved_shapes"], 1);
    assert_eq!(
        moved["model"]["voxels_by_part"],
        json!({"main": 144, "stock": 120})
    );
    let listed = server.ok("list_shapes", json!({"part": "stock"}));
    assert_eq!(listed["shapes"][0]["id"], "bar");
    assert_eq!(listed["shapes"][0]["part"], "stock");
    server.ok(
        "set_pose",
        json!({"name": "folded", "parts": {"stock": {"turn": [0, 0, 180]}}}),
    );
    let folded = server.ok("list_parts", json!({"pose": "folded", "details": true}));
    assert_eq!(folded["size"], json!([6, 12, 4]));
    assert_eq!(folded["overlaps"], json!([]));
    let error = server.error("list_parts", json!({"pose": 3}));
    assert!(error.contains("name of a pose"), "{error}");
    let shot = server.call(
        "capture",
        json!({"size": 256, "pose": {"stock": {"move": [0, -9, 0]}}, "parts": ["stock"]}),
    );
    assert_eq!(shot["content"][0]["type"], "image");
    let error = server.error("capture", json!({"hide": ["main"]}));
    assert!(error.contains("sits on them"), "{error}");
    let both = json!({"file": "gun.vox", "part": "stock", "separate": true});
    assert!(server.error("export", both).contains("not both"));
    let done = server.ok("export", json!({"file": "gun.vox", "separate": true}));
    assert_eq!(done["parts"].as_array().unwrap().len(), 2);
    assert!(folder.path().join("gun.stock.vox").exists());
    server.stop();
}

#[test]
fn the_tools_are_the_ones_promised() {
    let folder = tempfile::tempdir().unwrap();
    let mut server = Server::start(folder.path());
    let listed = server.request("tools/list", json!({}));
    let mut names: Vec<&str> = listed["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|tool| tool["name"].as_str().unwrap())
        .collect();
    names.sort_unstable();
    assert_eq!(
        names,
        [
            "add_part",
            "add_shape",
            "batch",
            "capture",
            "check",
            "create_project",
            "describe_project",
            "edit_color",
            "edit_part",
            "edit_shape",
            "erase_voxels",
            "exchange_part",
            "export",
            "list_clips",
            "list_parts",
            "list_shapes",
            "move_shapes",
            "open_project",
            "paint_voxels",
            "redo",
            "remove_clip",
            "remove_part",
            "remove_point",
            "remove_pose",
            "remove_shape",
            "reorder_shape",
            "save_part",
            "save_project",
            "set_clip",
            "set_palette",
            "set_point",
            "set_pose",
            "split_shape",
            "undo",
        ]
    );
    server.stop();
}

#[test]
fn an_agent_checks_its_model() {
    let folder = tempfile::tempdir().unwrap();
    let mut server = Server::start(folder.path());
    server.ok("create_project", json!({"file": "a.voxed.json"}));
    server.ok(
        "paint_voxels",
        json!({"color": "rust", "cells": [[0, 0, 0], [1, 0, 0], [5, 0, 0]]}),
    );
    let checked = server.ok("check", json!({}));
    assert_eq!(checked["loose_voxels"], 1);
    assert_eq!(checked["loose"][0]["bounds"]["min"], json!([5, 0, 0]));
    assert_eq!(checked["size"], json!([6, 1, 1]));
    assert!(
        !checked["unused_colors"]
            .as_array()
            .unwrap()
            .contains(&json!("rust"))
    );
    let error = server.error("check", json!({"voxel_metres": 0}));
    assert!(error.contains("voxel_metres"), "{error}");
    server.stop();
}
