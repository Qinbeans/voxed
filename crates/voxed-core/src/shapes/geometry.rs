//! What each kind of shape is, before it becomes cells.

use super::{Axis, Cell, Direction, Section, fill};
use crate::config::limits::{MAX_COORDINATE, MAX_EXTENT, MAX_THICKNESS};
use crate::error::{Error, Result};
use crate::voxels::Bounds;

/// The box of cells a shape fills or is fitted into.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Block {
    /// The corner with the lowest x, y and z.
    pub at: Cell,
    pub size: Cell,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Geometry {
    Box(Block),
    /// An ellipsoid touching all six sides of its block.
    Sphere(Block),
    Cylinder {
        block: Block,
        axis: Axis,
    },
    Cone {
        block: Block,
        /// Where the tip points.
        direction: Direction,
    },
    /// Half a block, cut corner to corner.
    Wedge {
        block: Block,
        /// Where it thins out to nothing.
        direction: Direction,
        /// The side left whole.
        flat: Direction,
    },
    Line {
        from: Cell,
        to: Cell,
        section: Section,
        /// Width and height; equal for a round line.
        thickness: [i32; 2],
    },
    Voxels {
        cells: Vec<Cell>,
    },
}

impl Geometry {
    /// Call `place` for every cell. A cell may come up more than once.
    pub fn fill(&self, place: &mut dyn FnMut(Cell)) {
        match self {
            Self::Box(block) => fill::block(*block, |_| true, place),
            Self::Sphere(block) => fill::sphere(*block, place),
            Self::Cylinder { block, axis } => fill::cylinder(*block, *axis, place),
            Self::Cone { block, direction } => fill::cone(*block, *direction, place),
            Self::Wedge {
                block,
                direction,
                flat,
            } => fill::wedge(*block, *direction, *flat, place),
            Self::Line {
                from,
                to,
                section: Section::Round,
                thickness: [thickness, _],
            } => fill::line(*from, *to, *thickness, place),
            Self::Line {
                from,
                to,
                section: Section::Box,
                thickness,
            } => fill::beam(*from, *to, *thickness, place),
            Self::Voxels { cells } => cells.iter().copied().for_each(place),
        }
    }

    /// The box around every cell, without filling anything.
    pub fn bounds(&self) -> Bounds {
        match self {
            Self::Box(block) | Self::Sphere(block) => block.bounds(),
            Self::Cylinder { block, .. } | Self::Cone { block, .. } | Self::Wedge { block, .. } => {
                block.bounds()
            }
            Self::Line {
                from,
                to,
                section,
                thickness,
            } => {
                let sides = match section {
                    Section::Round => [thickness[0]; 3],
                    Section::Box => fill::beam_sides(*from, *to, *thickness),
                };
                let low = sides.map(fill::brush_start);
                Bounds {
                    min: std::array::from_fn(|i| from[i].min(to[i]) + low[i]),
                    max: std::array::from_fn(|i| from[i].max(to[i]) + low[i] + sides[i]),
                }
            }
            Self::Voxels { cells } => cells
                .iter()
                .map(|cell| Bounds::of_cell(*cell))
                .reduce(Bounds::union)
                .unwrap_or_default(),
        }
    }

    /// Cells looked at by `fill`, which is what its time goes on.
    pub fn work(&self) -> u64 {
        match self {
            Self::Line {
                from,
                to,
                section,
                thickness: [width, height],
            } => {
                let slice = *width as u64 * *height as u64;
                let brush = match section {
                    Section::Round => slice * *width as u64,
                    Section::Box => slice,
                };
                (fill::line_steps(*from, *to) as u64 + 1) * brush
            }
            Self::Voxels { cells } => cells.len() as u64,
            _ => self.bounds().volume(),
        }
    }

    pub fn painted_cells(&self) -> usize {
        match self {
            Self::Voxels { cells } => cells.len(),
            _ => 0,
        }
    }

    /// Make a shape that has a size longer on one side, or shorter with a negative `by`. The
    /// opposite side stays where it is.
    pub fn grow(&mut self, side: Direction, by: i32) -> Result<()> {
        let block = match self {
            Self::Box(block) | Self::Sphere(block) => block,
            Self::Cylinder { block, .. } | Self::Cone { block, .. } | Self::Wedge { block, .. } => {
                block
            }
            Self::Line { .. } | Self::Voxels { .. } => {
                return Err(Error::invalid(
                    "grow is only for shapes with a size: change from, to and thickness of a \
                     line, and cells of voxels",
                ));
            }
        };
        let axis = side.axis();
        block.size[axis] = block.size[axis].saturating_add(by);
        if !side.is_positive() {
            block.at[axis] = block.at[axis].saturating_sub(by);
        }
        Ok(())
    }

    pub fn move_by(&mut self, offset: Cell) {
        let shift = |cell: &mut Cell| {
            for (value, by) in cell.iter_mut().zip(offset) {
                *value = value.saturating_add(by);
            }
        };
        match self {
            Self::Box(block) | Self::Sphere(block) => shift(&mut block.at),
            Self::Cylinder { block, .. } | Self::Cone { block, .. } | Self::Wedge { block, .. } => {
                shift(&mut block.at);
            }
            Self::Line { from, to, .. } => {
                shift(from);
                shift(to);
            }
            Self::Voxels { cells } => cells.iter_mut().for_each(shift),
        }
    }

    pub fn check(&self) -> Result<()> {
        match self {
            Self::Box(block) | Self::Sphere(block) => block.check(),
            Self::Cylinder { block, .. } | Self::Cone { block, .. } => block.check(),
            Self::Wedge {
                block,
                direction,
                flat,
            } => {
                if direction.axis() == flat.axis() {
                    return Err(Error::invalid(
                        "a wedge's direction (where it thins out) and flat (the side left \
                         whole) must be on different axes, for example direction \"+x\" and \
                         flat \"-z\" for a ramp going down to the right",
                    ));
                }
                block.check()
            }
            Self::Line {
                from,
                to,
                section,
                thickness,
            } => {
                check_cell("from", *from)?;
                check_cell("to", *to)?;
                check_thickness(*section, *thickness)
            }
            Self::Voxels { cells } => {
                if cells.is_empty() {
                    return Err(Error::invalid(
                        "cells is empty: give at least one [x, y, z]",
                    ));
                }
                cells.iter().try_for_each(|cell| check_cell("cells", *cell))
            }
        }
    }
}

impl Block {
    pub fn bounds(&self) -> Bounds {
        Bounds {
            min: self.at,
            max: std::array::from_fn(|i| self.at[i] + self.size[i]),
        }
    }

    fn check(&self) -> Result<()> {
        check_cell("at", self.at)?;
        if self.size.iter().all(|n| (1..=MAX_EXTENT).contains(n)) {
            return Ok(());
        }
        Err(Error::invalid(format!(
            "size {:?} is not allowed: every side must be 1 to {MAX_EXTENT} voxels, as [width \
             (x), depth (y), height (z)]",
            self.size
        )))
    }
}

fn check_thickness(section: Section, [width, height]: [i32; 2]) -> Result<()> {
    let (most, allowed) = match section {
        Section::Round => (MAX_THICKNESS, "one number for section \"round\""),
        Section::Box => (
            MAX_EXTENT,
            "one number or [width, height] for section \"box\"",
        ),
    };
    let fits = |side| (1..=most).contains(&side);
    if fits(width) && fits(height) && (width == height || section == Section::Box) {
        return Ok(());
    }
    Err(Error::invalid(format!(
        "thickness [{width}, {height}] is not allowed: use {allowed}, 1 to {most}"
    )))
}

fn check_cell(what: &str, cell: Cell) -> Result<()> {
    if cell
        .iter()
        .all(|n| (-MAX_COORDINATE..=MAX_COORDINATE).contains(n))
    {
        return Ok(());
    }
    Err(Error::invalid(format!(
        "{what} {cell:?} is too far away: every coordinate must be -{MAX_COORDINATE} to \
         {MAX_COORDINATE}"
    )))
}
