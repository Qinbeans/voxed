# VoxEd

A small voxel model editor, built so that a person and an AI agent can work on the same model.
A model is a list of shapes (boxes, spheres, lines and so on) that add, cut or recolour, so
"make the barrel 2 longer" is one edit. It is made for the props, guns and creatures of
Backup, a PS1-looking horror game, and exports the `.vox` files that game loads.

**What works today:** a window for people, an MCP server for agents, and a few commands. All three
make the same changes through the same code. There are no parts, joints or animation yet, and the
window and the server do not share an open project yet: save in one, then open in the other.

![A pistol in the VoxEd window](docs/window.png)

## Set up

You need Linux, [Rust](https://rustup.rs) 1.95 or newer, and for the window
[Node](https://nodejs.org) 24, [pnpm](https://pnpm.io) and
[Tauri's system packages](https://v2.tauri.app/start/prerequisites/#linux).

```sh
cargo build --release              # the command line and MCP server: target/release/voxed
pnpm install
pnpm tauri build --no-bundle       # the window: target/release/voxed-app
```

## Use the window

```sh
target/release/voxed-app                       # an empty project
target/release/voxed-app crate.voxed.json
```

- Click a shape to select it. Arrows move it, cubes resize it, and yellow balls are the ends of a
  line. Escape takes a drag back.
- Drag to turn the view, right-drag to shift it, scroll to zoom.
- Ctrl+Z, Ctrl+Shift+Z, Ctrl+S, Ctrl+O, Ctrl+N, and Delete do what you expect.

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
pnpm tauri dev                                    # the window, reloading as you edit
cargo run -- mcp --root /tmp                      # the server, from source

cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
pnpm lint && pnpm check && pnpm test
```

Without `--workspace`, cargo leaves out the window and needs none of Tauri's system packages.

- `crates/voxed-core`: shapes, operations, undo, files, meshing, drawing and export.
- `crates/voxed-cli`: the `voxed` command and its MCP server.
- `src-tauri`: the window's Rust side, which passes requests on to the core.
- `src`: what the window shows, in Svelte and three.js. It edits nothing itself.

Drawing is compared with the pictures in `crates/voxed-core/tests/pictures`. After changing it on
purpose, make new ones and look at them before committing:

```sh
VOXED_UPDATE_PICTURES=1 cargo test -p voxed-core --test drawing
```
