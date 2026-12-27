//! Putting shapes somewhere else: turned by quarters around the y axis, then moved.

use super::{Axis, Block, Cell, Direction, Geometry, Mirror, Shape};
use crate::error::Result;
use crate::voxels::{Bounds, VoxelGrid};

/// Takes whole cells to whole cells.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Placing {
    /// Each takes up (+z) to the right (+x).
    quarters: u8,
    shift: Cell,
}

/// A place something sits on, and its turn in degrees: 0, 90, 180 or 270.
pub type Anchor = ([f64; 3], u16);

impl Placing {
    /// What takes one anchor to another. `None` when cells would end up between cells.
    pub fn between((from, old): Anchor, (to, new): Anchor) -> Option<Self> {
        let quarters = ((i32::from(new) - i32::from(old)) / 90).rem_euclid(4) as u8;
        let turned = turn(quarters, from);
        let shift: [f64; 3] = std::array::from_fn(|i| to[i] - turned[i]);
        shift.iter().all(|n| n.fract() == 0.0).then(|| Self {
            quarters,
            shift: shift.map(|n| n as i32),
        })
    }

    /// Takes the turn of an anchor back, and stays as near to it as whole cells allow.
    pub fn upright((position, turned): Anchor) -> Self {
        let quarters = (4 - turned / 90 % 4) as u8 % 4;
        let back = turn(quarters, position);
        Self {
            quarters,
            shift: std::array::from_fn(|i| (position[i] - back[i]).round() as i32),
        }
    }

    pub fn is_none(&self) -> bool {
        self.quarters == 0 && self.shift == [0; 3]
    }

    pub fn quarters(&self) -> u8 {
        self.quarters
    }

    pub fn position(&self, position: [f64; 3]) -> [f64; 3] {
        let turned = turn(self.quarters, position);
        std::array::from_fn(|i| turned[i] + f64::from(self.shift[i]))
    }

    fn cell(&self, cell: Cell) -> Cell {
        // By its middle, as its low corner may become another one.
        let middle = self.position(cell.map(|n| f64::from(n) + 0.5));
        middle.map(|n| n.floor() as i32)
    }

    fn block(&self, block: Block) -> Block {
        let last = std::array::from_fn(|i| block.at[i] + block.size[i] - 1);
        let placed = Bounds::of_cell(self.cell(block.at)).union(Bounds::of_cell(self.cell(last)));
        Block {
            at: placed.min,
            size: placed.size(),
        }
    }

    fn axis(&self, axis: Axis) -> Axis {
        match axis {
            Axis::X if self.quarters % 2 == 1 => Axis::Z,
            Axis::Z if self.quarters % 2 == 1 => Axis::X,
            same => same,
        }
    }

    fn direction(&self, direction: Direction) -> Direction {
        use Direction::{MinusX, MinusZ, PlusX, PlusZ};
        let around = [PlusZ, PlusX, MinusZ, MinusX];
        let place = around.iter().position(|other| *other == direction);
        place.map_or(direction, |place| {
            around[(place + usize::from(self.quarters)) % 4]
        })
    }

    fn mirror(&self, mirror: Mirror) -> Mirror {
        let mut placed = Mirror::default();
        for (axis, plane) in mirror.planes().into_iter().enumerate() {
            let Some(plane) = plane else { continue };
            let at = self.position(std::array::from_fn(|i| if i == axis { plane } else { 0.0 }));
            match (axis, self.quarters % 2) {
                (1, _) => placed.y = Some(at[1]),
                (0, 0) | (2, 1) => placed.x = Some(at[0]),
                _ => placed.z = Some(at[2]),
            }
        }
        placed
    }

    fn geometry(&self, geometry: &Geometry) -> Geometry {
        match geometry {
            Geometry::Box(block) => Geometry::Box(self.block(*block)),
            Geometry::Sphere(block) => Geometry::Sphere(self.block(*block)),
            Geometry::Cylinder { block, axis } => Geometry::Cylinder {
                block: self.block(*block),
                axis: self.axis(*axis),
            },
            Geometry::Cone { block, direction } => Geometry::Cone {
                block: self.block(*block),
                direction: self.direction(*direction),
            },
            Geometry::Wedge {
                block,
                direction,
                flat,
            } => Geometry::Wedge {
                block: self.block(*block),
                direction: self.direction(*direction),
                flat: self.direction(*flat),
            },
            Geometry::Line {
                from,
                to,
                section,
                thickness: [width, height],
            } => Geometry::Line {
                from: self.cell(*from),
                to: self.cell(*to),
                section: *section,
                // Measured along two axes in their order, which a quarter turn swaps.
                thickness: if self.quarters % 2 == 1 {
                    [*height, *width]
                } else {
                    [*width, *height]
                },
            },
            Geometry::Voxels { .. } => self.cells(geometry),
        }
    }

    /// The same cells, painted one by one.
    fn cells(&self, geometry: &Geometry) -> Geometry {
        let mut cells = Vec::new();
        geometry.fill(&mut |cell| cells.push(self.cell(cell)));
        cells.sort_unstable();
        cells.dedup();
        Geometry::Voxels { cells }
    }

    /// Whether `placed` fills just the cells that `geometry` does when it is placed.
    fn is_exact(&self, geometry: &Geometry, placed: &Geometry) -> bool {
        let mut grid = VoxelGrid::new(placed.bounds());
        placed.fill(&mut |cell| {
            if let Some(cell) = grid.get_mut(cell) {
                *cell = 1;
            }
        });
        let mut inside = true;
        geometry.fill(&mut |cell| match grid.get_mut(self.cell(cell)) {
            Some(cell) if *cell != 0 => *cell = 2,
            _ => inside = false,
        });
        inside && grid.filled().all(|(_, mark)| mark == 2)
    }
}

impl Shape {
    /// Move and turn it with its row and mirror planes. A thick line may not be symmetric, and
    /// then becomes painted voxels, so that it keeps every cell. Says whether that was needed.
    pub fn place(&mut self, placing: &Placing) -> Result<bool> {
        let mut placed = placing.geometry(&self.geometry);
        let sure = placing.quarters == 0
            || matches!(self.geometry, Geometry::Box(_) | Geometry::Voxels { .. });
        let painted = !sure && !placing.is_exact(&self.geometry, &placed);
        if painted {
            placed = placing.cells(&self.geometry);
        }
        self.geometry = placed;
        self.mirror = placing.mirror(self.mirror);
        let step = turn(placing.quarters, self.repeat.step.map(f64::from));
        self.repeat.step = step.map(|n| n as i32);
        self.check()
            .map_err(|error| error.within(format!("shape {:?}", self.id)))?;
        Ok(painted)
    }
}

/// Around the y axis through the origin.
pub fn turn(quarters: u8, [x, y, z]: [f64; 3]) -> [f64; 3] {
    match quarters % 4 {
        0 => [x, y, z],
        1 => [z, y, -x],
        2 => [-x, y, -z],
        _ => [-z, y, x],
    }
}
