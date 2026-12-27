# VoxEd

A small voxel model editor, built so that a person and an AI agent can work on the same model.
A model is a list of shapes (boxes, spheres, lines and so on) that add, cut or recolour, so
"make the barrel 2 longer" is one edit. It is made for the props, guns and creatures of
Backup, a PS1-looking horror game, and exports the `.vox` files that game loads.

**What works today:** a window for people, an MCP server for agents, and a few commands. All three
make the same changes through the same code, and an agent can work on the project you have open in
the window while you watch. Models can have parts that sit on each other, stand in poses, and move in
clips such as a reload.

![A pistol in the VoxEd window](docs/window.png)

## Set up

You need Linux, [Rust](https://rustup.rs) 1.95 or newer, and for the window
[Node](https://nodejs.org) 24, [pnpm](https://pnpm.io) and
[Tauri's system packages](https://v2.tauri.app/start/prerequisites/#linux).

Each [release](https://github.com/Qinbeans/VoxEd/releases) has the command line, the window as an
AppImage, an `.rpm` and a `.deb`, and their `SHA256SUMS`. They are built on Ubuntu 24.04, so they need
a system at least as new. On Fedora, `sudo dnf install ./VoxEd-*.x86_64.rpm` in the folder with the
download installs the window. To build from source:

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
- **PS1** above the view shows the model roughly as the game draws it: 240 lines of pixels, and
  vertices that snap to those pixels, so edges jump as the view turns or a clip plays. The names of
  points are left out in it.
- If the model has poses or clips, choose one in the bar below it. A clip plays, pauses, steps, repeats
  and goes slower there. Go back to **As modelled** to edit.
- Ctrl+Z, Ctrl+Shift+Z, Ctrl+S, Ctrl+O, Ctrl+N, and Delete do what you expect.

## Watch an agent work

Press **Agents** in the window, switch it on, and copy the Claude Code command (or the same as
JSON, for other programs). An agent with those settings works on the project you have open: each
change shows at once, marked in green, and a batch is played back step by step.

- **You both edit.** Only what each of you changes is changed; on the same setting, the last one
  wins. What you are dragging or typing stays yours while the agent works.
- **Undo is shared.** You can undo anything. The agent can undo only its own changes, back to the
  last one of yours, and cannot redo what you undid.
- **Your work is safe.** The agent cannot open or start another project while this one has unsaved
  changes. It reads and writes files only in the project's folder, so save a new project once
  before it can do either.
- **Only agents you allow.** The server is off until you switch it on, listens on `127.0.0.1`
  only, and wants a token with every request. It refuses web pages. **New token** shuts out
  everybody who has the old one. The choice and the token are kept in `agents.json` in the app's
  configuration folder, readable by you alone.

## Use it from an agent without the window

`voxed mcp` speaks the Model Context Protocol over stdio. It reads and writes only inside the
folder given as `--root`. For Claude Code, run this in this repository:

```sh
claude mcp add voxed -- "$PWD/target/release/voxed" mcp --root /path/to/your/models
```

The agent can then create a project, add and edit shapes, look at pictures of the result, undo,
save, and export.

## Weathering

A shape that adds or recolours may have `weather`, which mixes a few palette colours over it:

```json
{ "weather": { "colors": ["rust", "rust-dark"], "amount": 0.2, "seed": 3, "grain": 2 } }
```

`amount` is the share of cells that change (default 0.25), and `grain` the side of the patches in
voxels (default 1). The same seed gives the same pattern every time. The pattern belongs to the
place: shapes with the same settings match where they meet, and a shape that is moved gets other
cells. Fine grain costs many triangles, which `check` shows. Agents give it to `add_shape` and
`edit_shape`, where `{}` takes it off; the window keeps it but cannot change it yet.

## Check a model

`check`, as a tool and a command, tells what is easy to miss in a picture:

- **size** in voxels and in metres, and the number of **voxels** and **triangles** as meshed, also
  for each part. A voxel is taken to be 0.0025 m, as for Backup's guns, unless `voxel_metres` says
  otherwise.
- **loose voxels**: pieces that no face joins to the largest piece of their part, with where they
  are. Touching by an edge or a corner does not count.
- **unused colours**: palette colours that no voxel has.

## Parts and poses

A model whose pieces move or are swapped, such as a gun, is divided into parts. All parts use one set
of coordinates, so a part is modelled where it belongs.

- One part, the root, sits on nothing. Every other part sits on a named point of another part, and
  moves when that point is moved: a longer body takes the barrel along.
- Each part may be 255 voxels on each side, and the whole model longer than that. A cut or recolour
  works only in its own part.
- A **pose** turns and moves parts, such as a stock folded. What sits on a part follows it.

Agents make them. To divide a model that is already there:

1. `set_point` where the stock joins the body, and `add_part` a stock on that point. Its `joint` is
   what it turns about, if that is not the point itself.
2. `split_shape` cuts a shape that belongs to both. The model stays the same.
3. `move_shapes` puts shapes in the new part, many at once with `*`.
4. `set_pose` with `{"stock": {"turn": [0, 0, 180]}}`, then look with `capture`, and with
   `list_parts`, which tells how large the model is in that pose and which parts are in each other's
   way.

### Exchanging parts

A part can live in a file of its own, to be put in place of another. That file is an ordinary project
whose root has a `mount`: the name of the point it is made for, and where that point is.

- `save_part` writes such a file from a part. Open it to make a variant, such as a longer barrel.
- `exchange_part` puts the part from a file in place of one. The new part takes over the name, so poses
  still work, and its mount goes onto the point the old one sat on. What was attached goes to the points
  with the same names. What finds none is removed and listed as `left_off`. One undo brings it all back.
- `add_part` with a `file` puts one on an empty point, such as a light on a rail.
- `capture` with `{"with": {"barrel": "parts/barrel_long.voxed.json"}}` shows an exchange without making
  it. The name may be a part's or a point's, and `null` shows the model without what is there.

A point may have a `turn` of 0, 90, 180 or 270 degrees around the y axis, and what sits on it is turned
so. Seen from the front, 90 takes a part's top to the right. So one light, made as if for a rail on top,
also fits a rail on the right (90), below (180) or on the left (270).

A colour that has the same name and value in both files is shared; with another value it gets a new
name, as do shape ids that are taken. If the file has a pose with the new part in it, that comes along
and replaces how this part stands in the pose of that name. A shape that cannot be turned exactly, such
as some slanted lines, becomes painted voxels, and the answer says so. VoxEd checks only names: which
part fits which gun is for the game to say.

The window lists shapes by part.

## Clips

A **clip** moves parts over time. Agents make them, and the window plays them.

```json
{
	"name": "reload",
	"duration": 2.4,
	"tracks": {
		"magazine": [
			{ "at": 0.15, "then": "ease_in" },
			{ "at": 0.5, "move": [0, 9, -70], "then": "hold" },
			{ "at": 1.1, "move": [0, 9, -70], "then": "ease_out" },
			{ "at": 1.5 }
		]
	},
	"markers": [{ "name": "magazine_out", "at": 0.2 }]
}
```

- `set_clip` takes this and replaces the whole clip of that name. `loop` is `false` if left out.
- A track has the keys of one part. `turn` and `move` mean the same as in a pose, and what is left out
  is zero. Before its first key and after its last one, a part stands as in that key.
- `then` is how the part goes on to the next key: `linear` (the default), `ease`, `ease_in`,
  `ease_out`, or `hold`, which stays and then jumps.
- A **marker** names a moment for the game, such as when a sound plays or a hand lets go.
- `capture` with `clip` draws a strip of moments side by side; `times` chooses them, and `at` draws only
  one. `list_parts` with `clip` and `at` tells which parts are in each other's way at that moment.
- Parts cannot be hidden in a clip. Move a magazine far enough away to be out of sight.

The window plays 12 poses a second, as the game does, and a change by an agent shows while it plays.
`save_part` and `exchange_part` take along the part's own tracks, as they do its poses. If the clip is
there already, the new part's keys are stretched to its duration.

## Use it from a terminal

```sh
voxed describe crate.voxed.json
voxed capture crate.voxed.json crate.png --view three-quarter
voxed capture gun.voxed.json folded.png --pose folded --hide magazine
voxed capture gun.voxed.json reload.png --clip reload   # a strip; --at 0.5 for one moment
voxed capture gun.voxed.json long.png --with barrel=parts/barrel_long.voxed.json
voxed parts gun.voxed.json --pose folded          # sizes and overlaps; --details for more
voxed check gun.voxed.json --part magazine        # loose voxels, size, triangles, unused colours
voxed save-part gun.voxed.json barrel parts/barrel.voxed.json
voxed export crate.voxed.json crate.vox
voxed export gun.voxed.json gun.vox --separate    # or --part barrel
```

Projects are readable JSON, so changes show up in git.

## Exported files

`.vox` files are cropped to their voxels and start at `[0, 0, 0]`. x is right, y away from the viewer,
z up. A project with one part and nothing else is exported as `NAME.vox`, with its points in
`NAME.points.json`. Any other gets a rig, `NAME.rig.json`:

| Export     | Files                                                                            |
| ---------- | -------------------------------------------------------------------------------- |
| Default    | `gun.vox` with one model for each part, and `gun.rig.json`                       |
| `separate` | `gun.PART.vox` and `gun.PART.rig.json` for each part, and `gun.rig.json` for all |
| `part`     | `NAME.vox` and `NAME.rig.json` for that part alone                               |

```json
{
	"name": "Gun",
	"parts": [
		{
			"name": "body",
			"model": "gun.vox#0",
			"joint": [8, 2, 0],
			"attach": [0, 0, 0],
			"points": { "stock": [8, 0, 32], "sight": [8, 38, 49] }
		},
		{
			"name": "stock",
			"model": "gun.vox#1",
			"joint": [15, 80, 46],
			"attach": [16, 0, 33],
			"parent": "body",
			"mount": { "point": "stock", "position": [7, 80, 45] }
		}
	],
	"poses": { "folded": { "stock": { "turn": [0, 0, 180], "move": [0, 0, 0] } } },
	"clips": {
		"unfold": {
			"duration": 0.5,
			"loop": false,
			"tracks": [
				{
					"part": "stock",
					"keys": [[0, [0, 0, 180]], [0.5, [0, 0, 0]]]
				}
			],
			"markers": [{ "name": "stock_locked", "at": 0.5 }]
		}
	}
}
```

- `model` is relative to the rig. `#1` is the second model in the file; without it, the first.
- `joint` is what the part turns about, in its own cells. `attach` is the same place in its parent's
  cells. So at rest a part is moved by `attach - joint`, and by the same of everything it sits on.
  Without a `parent`, `attach` is where the joint is in the project.
- `points` are in the part's own cells. A whole number lies between cells, a half in the middle of one.
- `turns`, in a part or a points file, has the points with a turn, in degrees around the y axis:
  `{ "rail_left": 270 }`. All others have none.
- `mount` is for swapping: the name of the point the part sits on, and where that is in the part's own
  cells. Its `turn`, if it has one, is how far the part is turned already. To put another part there,
  take the parent's point with that name. Turn the part around the y axis by the point's turn minus
  `mount.turn`, where 90 takes +z to +x, and then move it so that `mount.position` is on the point. Its
  joint goes along, and so do its own points, whose turns grow by the same. A part's own file has a
  `mount` and no `parent`.
- `poses` hold the parts that stand differently. `turn` is in degrees about the model's x, then y, then
  z axis, around the joint, counter-clockwise when the axis points at you: `[0, 0, 90]` turns +x
  towards +y. `move` comes after it, in voxels. Both happen before the parent's own turn and move, so
  a part follows its parent. A part's own file has the poses it is in.
- `clips` hold a track for each part that moves. `keys` are `[seconds, turn]`, and `moves`, if the part
  is moved too, are `[seconds, move]`. Both mean the same as in a pose. Go evenly from each key to the
  next: easing is written as several keys, and a jump as two keys 0.001 seconds apart. A part's own
  file has only its own tracks, with all markers.

Dungeon and Friends reads the first five fields of a part and the `keys` of clips as they are; it
ignores the others.
**A game that swaps y and z must turn the other way.** Taking (x, y, z) to (x, z, y) makes a mirror
image, so about the axes as they are there, every angle changes its sign, in poses and in clips. Moves only swap y and z.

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
- `crates/voxed-mcp`: the MCP tools, served over stdio or, by the window, over HTTP.
- `crates/voxed-cli`: the `voxed` command.
- `src-tauri`: the window's Rust side, which passes requests on to the core and lets agents join.
- `src`: what the window shows, in Svelte and three.js. It edits nothing itself.

A release is made by changing the version in the root `Cargo.toml`, the only place it is set, and
running `cargo check` so that `Cargo.lock` follows. When that reaches `main`, it is built, tagged
and published.

Drawing is compared with the pictures in `crates/voxed-core/tests/pictures`. After changing it on
purpose, make new ones and look at them before committing:

```sh
VOXED_UPDATE_PICTURES=1 cargo test -p voxed-core --test drawing
```
