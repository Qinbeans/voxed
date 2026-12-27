//! MagicaVoxel `.vox`, as the game's reader and raylib's `vox_loader.h` expect it.

use serde::Serialize;

use crate::document::Palette;
use crate::error::{Error, Result};
use crate::shapes::Cell;
use crate::voxels::VoxelGrid;

/// Colours in the RGBA chunk. The format says 256, but raylib reads exactly 255 and would
/// take four more bytes for the start of another chunk.
const COLORS: usize = 255;

/// A finished `.vox` file with one model.
#[derive(Clone, Debug)]
pub struct VoxFile {
    pub bytes: Vec<u8>,
    pub model: VoxModel,
}

/// One model in a `.vox` file, and how its cells relate to the project's.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct VoxModel {
    pub size: [i32; 3],
    pub voxels: usize,
    /// `.vox` cells start at 0, so a project cell minus this is the cell in the file. It is
    /// what turns a joint measured in the project into one in the game.
    pub offset: Cell,
}

/// Write the filled cells, cropped to the box around them.
pub fn to_vox(grid: &VoxelGrid, palette: &Palette) -> Result<VoxFile> {
    let mut children = Vec::new();
    let model = add_model(&mut children, grid)?;
    Ok(VoxFile {
        bytes: finish(children, palette),
        model,
    })
}

/// Write several models into one file, in this order, each cropped on its own.
pub fn to_vox_models<'a>(
    grids: impl IntoIterator<Item = &'a VoxelGrid>,
    palette: &Palette,
) -> Result<(Vec<u8>, Vec<VoxModel>)> {
    let mut children = Vec::new();
    let models = grids.into_iter().map(|grid| add_model(&mut children, grid));
    let models = models.collect::<Result<_>>()?;
    Ok((finish(children, palette), models))
}

fn add_model(children: &mut Vec<u8>, grid: &VoxelGrid) -> Result<VoxModel> {
    let Some(bounds) = grid.filled_bounds() else {
        return Err(Error::conflict(
            "there are no voxels here, so there is nothing to export: add a shape first",
        ));
    };
    let size = bounds.size();
    let mut cells = Vec::new();
    for (cell, color) in grid.filled() {
        // Building refuses parts longer than a byte can count.
        cells.extend((0..3).map(|i| (cell[i] - bounds.min[i]) as u8));
        cells.push(color);
    }
    let voxels = cells.len() / 4;
    let sides: Vec<u8> = size.iter().flat_map(|n| n.to_le_bytes()).collect();
    chunk(children, b"SIZE", &sides, &[]);
    let mut body = (voxels as u32).to_le_bytes().to_vec();
    body.append(&mut cells);
    chunk(children, b"XYZI", &body, &[]);
    Ok(VoxModel {
        size,
        voxels,
        offset: bounds.min,
    })
}

/// The palette comes last, because raylib may lose its place after it.
fn finish(mut children: Vec<u8>, palette: &Palette) -> Vec<u8> {
    let mut table: Vec<u8> = palette
        .colors
        .iter()
        .flat_map(|color| {
            let [r, g, b] = color.color.0;
            [r, g, b, 255]
        })
        .collect();
    table.resize(COLORS * 4, 0);
    chunk(&mut children, b"RGBA", &table, &[]);

    let mut bytes = b"VOX ".to_vec();
    bytes.extend(150u32.to_le_bytes());
    chunk(&mut bytes, b"MAIN", &[], &children);
    bytes
}

/// One chunk: its name, the length of its content and of its children, then both.
fn chunk(out: &mut Vec<u8>, name: &[u8; 4], content: &[u8], children: &[u8]) {
    out.extend(name);
    out.extend((content.len() as u32).to_le_bytes());
    out.extend((children.len() as u32).to_le_bytes());
    out.extend(content);
    out.extend(children);
}
