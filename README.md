# VoxEd

A small voxel model editor, built so that a person and an AI agent can work on the same model.
A model is a list of shapes (boxes, spheres, lines and so on) that add, cut or recolour, so
"make the barrel 2 longer" is one edit. It is made for the props, guns and creatures of
Backup, a PS1-looking horror game, and exports the `.vox` files that game loads.

**What works today:** the editor's core, an MCP server for agents, and a few commands. There is
no window yet, and no parts, joints or animation.

## Set up

You need Linux and [Rust](https://rustup.rs) 1.95 or newer.

```sh
cargo build --release      # makes target/release/voxed
```

## Use it from an agent

`voxed mcp` speaks the Model Context Protocol over stdio. It reads and writes only inside the
folder given as `--root`. For Claude Code, run this in this repository:

```sh
claude mcp add voxed -- "$PWD/target/release/voxed" mcp --root /path/to/your/models
```

The agent can then create a project, add and edit shapes, look at pictures of the result, undo,
save, and export.

## Use it from a terminal

```sh
voxed describe crate.voxed.json
voxed capture crate.voxed.json crate.png --view three-quarter
voxed export crate.voxed.json crate.vox
```

Projects are readable JSON, so changes show up in git.

## Develop

```sh
cargo run -- mcp --root /tmp                      # the server, from source
cargo test
cargo fmt --check
cargo clippy --all-targets -- -D warnings
```

- `crates/voxed-core`: shapes, operations, undo, files, meshing, drawing and export.
- `crates/voxed-cli`: the `voxed` command and its MCP server.

Drawing is compared with the pictures in `crates/voxed-core/tests/pictures`. After changing it on
purpose, make new ones and look at them before committing:

```sh
VOXED_UPDATE_PICTURES=1 cargo test -p voxed-core --test drawing
```
