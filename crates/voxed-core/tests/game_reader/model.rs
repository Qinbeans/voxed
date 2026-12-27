//! Voxel grids, and the MagicaVoxel `.vox` files beam loads them from.
//!
//! beam reads `.vox` through raylib's `vox_loader.h`, which has two hardcoded
//! behaviours that every caller has to design around. Both are captured by
//! [`VoxelModel::placement`]:
//!
//! * one voxel is [`VOXEL_UNITS`] (0.25) world units, and that is not configurable
//! * models are not origin-centred, and their world Z anchor comes from chunk
//!   padding rather than from the model's own size
//!
//! Coordinates in this module are MagicaVoxel's -- X right, Y depth, **Z up**.
//! raylib remaps them to its own Y-up space on load; see [`MAGICA_TO_WORLD_AXES`].

use std::collections::BTreeMap;
use std::path::Path;

use anyhow::{Context, Result, bail};

/// World units per voxel. raylib's vox loader hardcodes `float scale = 0.25`.
pub const VOXEL_UNITS: f64 = 0.25;

/// The loader pads voxel arrays up to a multiple of this on every axis.
///
/// The Z-up to Y-up flip is computed against the *padded* extent, which is why a
/// model's world Z anchor depends on the padding and not on its declared size.
pub const CHUNK_PAD: i32 = 16;

pub const MAGICA_TO_WORLD_AXES: &str =
    "magica X -> world X, magica Z -> world Y (up), magica Y -> world Z (flipped)";

/// Colours a `.vox` palette can carry, as raylib reads it.
///
/// The format reserves 256 slots, but raylib's loader reads `256 - 1` of them
/// into palette indices 1..255. See [`write_models`] for why that matters.
pub const PALETTE_ENTRIES: usize = 255;

/// Largest extent on any axis: `.vox` stores each coordinate in a single byte.
pub const AXIS_MAX: i32 = 255;

pub type Rgba = [u8; 4];
pub type Cell = (i32, i32, i32);
pub type Palette = BTreeMap<u8, Rgba>;

/// Where a model lands once beam has loaded it, in world units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placement {
    /// World-space extents, as (x, y-up, z).
    pub size: [f64; 3],
    /// Pass to `set_pivot` to rotate and position about the centre.
    pub pivot: [f64; 3],
    /// Pass to `set_scale` for one voxel to equal one world unit.
    pub unit_scale: f64,
}

/// Register a colour in a palette and return its index, reusing a match.
pub fn add_color(palette: &mut Palette, rgba: Rgba) -> Result<u8> {
    if let Some((index, _)) = palette.iter().find(|(_, have)| **have == rgba) {
        return Ok(*index);
    }
    let index = palette.keys().next_back().map_or(1, |&i| i as usize + 1);
    if index > PALETTE_ENTRIES {
        bail!("a voxel palette holds at most {PALETTE_ENTRIES} colours");
    }
    palette.insert(index as u8, rgba);
    Ok(index as u8)
}

/// A sparse voxel grid in MagicaVoxel coordinates.
///
/// Index 0 means empty; 1..=255 index into `palette`.
#[derive(Clone, Debug)]
pub struct VoxelModel {
    pub size: Cell,
    pub palette: Palette,
    cells: BTreeMap<Cell, u8>,
}

impl VoxelModel {
    /// Create an empty grid of the given size, in voxels.
    pub fn new(size_x: i32, size_y: i32, size_z: i32) -> Result<Self> {
        for (axis, value) in ["x", "y", "z"].into_iter().zip([size_x, size_y, size_z]) {
            if !(1..=AXIS_MAX).contains(&value) {
                bail!(
                    "size {axis}={value} is out of range: .vox stores each voxel \
                     coordinate in one byte, so every axis must be 1..{AXIS_MAX}"
                );
            }
        }
        Ok(Self {
            size: (size_x, size_y, size_z),
            palette: Palette::new(),
            cells: BTreeMap::new(),
        })
    }

    /// Count the voxels actually set.
    pub fn len(&self) -> usize {
        self.cells.len()
    }

    pub fn is_empty(&self) -> bool {
        self.cells.is_empty()
    }

    /// Every set voxel and its palette index, sorted by coordinate.
    pub fn cells(&self) -> impl Iterator<Item = (Cell, u8)> + '_ {
        self.cells.iter().map(|(cell, index)| (*cell, *index))
    }

    pub fn in_bounds(&self, x: i32, y: i32, z: i32) -> bool {
        let (sx, sy, sz) = self.size;
        (0..sx).contains(&x) && (0..sy).contains(&y) && (0..sz).contains(&z)
    }

    /// Place a voxel, or clear one with index 0.
    ///
    /// Out of bounds is an error rather than a silently dropped voxel, because a
    /// generator quietly losing geometry is far harder to notice than a crash.
    pub fn set(&mut self, x: i32, y: i32, z: i32, index: u8) -> Result<()> {
        if !self.in_bounds(x, y, z) {
            bail!("({x}, {y}, {z}) is outside a {:?} model", self.size);
        }
        if index == 0 {
            self.cells.remove(&(x, y, z));
        } else {
            self.cells.insert((x, y, z), index);
        }
        Ok(())
    }

    /// The palette index at a coordinate, or 0 where nothing is set.
    pub fn get(&self, x: i32, y: i32, z: i32) -> u8 {
        self.cells.get(&(x, y, z)).copied().unwrap_or(0)
    }

    /// Fill the inclusive box spanned by two corners.
    pub fn fill_box(&mut self, a: Cell, b: Cell, index: u8) -> Result<()> {
        for x in a.0.min(b.0)..=a.0.max(b.0) {
            for y in a.1.min(b.1)..=a.1.max(b.1) {
                for z in a.2.min(b.2)..=a.2.max(b.2) {
                    self.set(x, y, z, index)?;
                }
            }
        }
        Ok(())
    }

    pub fn add_color(&mut self, rgba: Rgba) -> Result<u8> {
        add_color(&mut self.palette, rgba)
    }

    /// Predict where beam will put this model, without loading it.
    ///
    /// Prefer the loaded model's own bounding box when there is one: this mirrors
    /// the loader's arithmetic, so it is only ever as correct as the loader
    /// version it was written against.
    pub fn placement(&self) -> Placement {
        let (sx, sy, sz) = self.size;
        let (x, y, z) = (f64::from(sx), f64::from(sy), f64::from(sz));
        let padded_depth = f64::from((sy + CHUNK_PAD - 1) / CHUNK_PAD * CHUNK_PAD);
        Placement {
            size: [x * VOXEL_UNITS, z * VOXEL_UNITS, y * VOXEL_UNITS],
            pivot: [
                x * VOXEL_UNITS / 2.0,
                z * VOXEL_UNITS / 2.0,
                (padded_depth - y / 2.0) * VOXEL_UNITS,
            ],
            unit_scale: 1.0 / VOXEL_UNITS,
        }
    }

    /// Write this model as a `.vox` file, returning the byte count.
    pub fn write(&self, path: &Path) -> Result<usize> {
        if self.cells.is_empty() {
            bail!("refusing to write a .vox with no voxels in it");
        }
        let cells: Vec<_> = self.cells().collect();
        write_file(path, &[(self.size, cells)], &self.palette)
    }

    /// Parse a `.vox` file and return its first model.
    ///
    /// Most files hold exactly one. A file holding several -- which is what a
    /// character authored as one object per limb looks like -- needs
    /// [`VoxelModel::read_all`].
    pub fn read(path: &Path) -> Result<Self> {
        match Self::read_all(path)?.into_iter().next() {
            Some(model) => Ok(model),
            None => bail!(
                "{} has no SIZE chunk, so contains no models",
                path.display()
            ),
        }
    }

    /// Parse every model in a `.vox` file, in the order they appear.
    ///
    /// MagicaVoxel writes one SIZE/XYZI pair per model, so the two have to be
    /// paired up as they are met. The palette is file-wide, so every returned
    /// model shares it.
    pub fn read_all(path: &Path) -> Result<Vec<Self>> {
        let shown = path.display();
        let data = std::fs::read(path).with_context(|| format!("cannot read {shown}"))?;
        if !data.starts_with(b"VOX ") {
            let magic = data[..data.len().min(4)].escape_ascii();
            bail!("{shown} is not a .vox file (magic was b'{magic}')");
        }
        let short = || format!("{shown} is cut short");
        let version = read_u32(&data, 4).with_context(short)?;
        if version != 150 && version != 200 {
            bail!("{shown} has unsupported .vox version {version}");
        }

        let mut models: Vec<Self> = Vec::new();
        let mut pending: Vec<Vec<[u8; 4]>> = Vec::new();
        let mut palette = Palette::new();
        // MAIN carries no content of its own, so skipping past its (zero-length)
        // body walks straight into its children: the file is effectively flat.
        let mut offset = 8;
        while offset + 12 <= data.len() {
            let name = &data[offset..offset + 4];
            let size = read_u32(&data, offset + 4).with_context(short)? as usize;
            offset += 12;
            match name {
                b"MAIN" => continue,
                b"SIZE" => {
                    let mut axis = [0i32; 3];
                    for (i, slot) in axis.iter_mut().enumerate() {
                        let value = read_u32(&data, offset + i * 4).with_context(short)?;
                        *slot = i32::try_from(value).unwrap_or(i32::MAX);
                    }
                    models.push(Self::new(axis[0], axis[1], axis[2])?);
                    pending.push(Vec::new());
                }
                b"XYZI" => {
                    let Some(cells) = pending.last_mut() else {
                        bail!("{shown} has an XYZI chunk before any SIZE chunk");
                    };
                    let count = read_u32(&data, offset).with_context(short)? as usize;
                    let body = data[offset + 4..].get(..count.saturating_mul(4));
                    let body = body.with_context(short)?;
                    cells.extend(body.chunks_exact(4).map(|c| [c[0], c[1], c[2], c[3]]));
                }
                b"RGBA" => {
                    let body = data[offset..].get(..PALETTE_ENTRIES * 4);
                    palette = (1..=255u8)
                        .zip(body.with_context(short)?.chunks_exact(4))
                        .map(|(i, c)| (i, [c[0], c[1], c[2], c[3]]))
                        .filter(|(_, c)| *c != [0; 4])
                        .collect();
                }
                _ => {}
            }
            offset = offset.saturating_add(size);
        }

        for (model, cells) in models.iter_mut().zip(pending) {
            for [x, y, z, index] in cells {
                model.set(x.into(), y.into(), z.into(), index)?;
            }
            model.palette = palette.clone();
        }
        Ok(models)
    }
}

/// Write several models into one `.vox`, returning the byte count.
///
/// This is what a character authored as one object per limb looks like, and what
/// [`VoxelModel::read_all`] reads back. The palette is file-wide, so each model's
/// colours are merged into one table and its indices remapped -- two parts that
/// both used index 1 for different colours keep both.
pub fn write_models(path: &Path, models: &[&VoxelModel]) -> Result<usize> {
    if models.is_empty() {
        bail!("refusing to write a .vox with no models in it");
    }
    let mut palette = Palette::new();
    let mut remapped = Vec::new();
    for model in models {
        let mut cells = Vec::new();
        for (cell, index) in model.cells() {
            let Some(&colour) = model.palette.get(&index) else {
                continue;
            };
            let index = add_color(&mut palette, colour).with_context(|| {
                format!(
                    "these models need more than the {PALETTE_ENTRIES} colours one .vox \
                     palette can hold"
                )
            })?;
            cells.push((cell, index));
        }
        remapped.push((model.size, cells));
    }
    write_file(path, &remapped, &palette)
}

fn write_file(path: &Path, models: &[(Cell, Vec<(Cell, u8)>)], palette: &Palette) -> Result<usize> {
    let mut children = Vec::new();
    for ((sx, sy, sz), cells) in models {
        let mut body = Vec::new();
        for axis in [sx, sy, sz] {
            body.extend((*axis as u32).to_le_bytes());
        }
        chunk(&mut children, b"SIZE", &body, &[]);
        body.clear();
        body.extend((cells.len() as u32).to_le_bytes());
        for ((x, y, z), index) in cells {
            body.extend([*x as u8, *y as u8, *z as u8, *index]);
        }
        chunk(&mut children, b"XYZI", &body, &[]);
    }
    // Entry i here becomes palette index i+1, hence starting at 1.
    //
    // RGBA must be the LAST chunk, and must carry PALETTE_ENTRIES (255) colours
    // rather than the format's 256. raylib consumes exactly 1020 bytes; emitting
    // the conformant 1024 leaves its cursor four bytes adrift, which sends it
    // reading a chunk header past the palette. Geometry survives that either way,
    // but there is no reason to write one that trips it.
    let table: Vec<u8> = (1..=255u8)
        .flat_map(|i| palette.get(&i).copied().unwrap_or([0; 4]))
        .collect();
    chunk(&mut children, b"RGBA", &table, &[]);

    let mut data = b"VOX ".to_vec();
    data.extend(150u32.to_le_bytes());
    chunk(&mut data, b"MAIN", &[], &children);
    write_bytes(path, &data)?;
    Ok(data.len())
}

/// Write a file, making the directories it sits in.
pub fn write_bytes(path: &Path, data: &[u8]) -> Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .with_context(|| format!("cannot create {}", parent.display()))?;
    }
    std::fs::write(path, data).with_context(|| format!("cannot write {}", path.display()))
}

/// One `.vox` chunk: id, content length, children length, then both.
fn chunk(out: &mut Vec<u8>, name: &[u8; 4], content: &[u8], children: &[u8]) {
    out.extend(name);
    out.extend((content.len() as u32).to_le_bytes());
    out.extend((children.len() as u32).to_le_bytes());
    out.extend(content);
    out.extend(children);
}

fn read_u32(data: &[u8], offset: usize) -> Option<u32> {
    let bytes = data.get(offset..offset.checked_add(4)?)?;
    Some(u32::from_le_bytes(bytes.try_into().ok()?))
}
