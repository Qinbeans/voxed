//! Shapes as they are written in tool calls and project files: one flat object, with the
//! fields that its `kind` needs.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{
    Axis, Block, Cell, Direction, Geometry, Mirror, Mode, Repeat, Section, Shape, Thickness,
    Weather,
};
use crate::error::{Error, Result, list};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
#[schemars(inline)]
pub enum Kind {
    Box,
    Sphere,
    Cylinder,
    Cone,
    Wedge,
    Line,
    Voxels,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Self::Box => "box",
            Self::Sphere => "sphere",
            Self::Cylinder => "cylinder",
            Self::Cone => "cone",
            Self::Wedge => "wedge",
            Self::Line => "line",
            Self::Voxels => "voxels",
        }
    }

    /// The fields that place this kind: what it needs, then what it may have.
    fn fields(self) -> (&'static [&'static str], &'static [&'static str]) {
        match self {
            Self::Box | Self::Sphere => (&["at", "size"], &[]),
            Self::Cylinder => (&["at", "size"], &["axis"]),
            Self::Cone => (&["at", "size"], &["direction"]),
            Self::Wedge => (&["at", "size"], &["direction", "flat"]),
            Self::Line => (&["from", "to"], &["section", "thickness"]),
            Self::Voxels => (&["cells"], &[]),
        }
    }

    fn uses(self, field: &str) -> bool {
        let (needed, optional) = self.fields();
        needed.contains(&field) || optional.contains(&field)
    }
}

/// A shape. Which fields apply depends on kind:
/// box, sphere: at, size. cylinder: at, size, axis. cone: at, size, direction.
/// wedge: at, size, direction, flat. line: from, to, section, thickness. voxels: cells.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ShapeSpec {
    /// Name to edit it by later, such as "lid". Left out, one like "box-3" is made.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The part to add it to. Default: the one that sits on nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub part: Option<String>,
    pub kind: Kind,
    /// "add" (default) fills cells, "cut" empties them, "recolor" changes only the colour of
    /// cells already filled.
    #[serde(default)]
    pub mode: Mode,
    /// Name of a palette colour. Needed unless mode is "cut".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    /// Mix a few other colours into it, for wear and dirt, for example {"colors": ["rust",
    /// "rust-dark"], "amount": 0.2, "seed": 3, "grain": 2}.
    #[serde(default, skip_serializing_if = "Weather::is_none")]
    pub weather: Weather,
    /// Lowest corner [x, y, z]: x is right, y away from the viewer, z up.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<Cell>,
    /// [width (x), depth (y), height (z)] in voxels, each 1 to 255. Round shapes fill this
    /// box side to side, so unequal sides make ellipses.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<Cell>,
    /// Cylinder: the axis its length runs along. Default "z", standing up.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub axis: Option<Axis>,
    /// Cone: where the tip points, default "+z". Wedge: the side it thins out towards,
    /// default "+x".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub direction: Option<Direction>,
    /// Wedge: the side left whole, default "-z", which makes a ramp on the ground.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flat: Option<Direction>,
    /// Line: the cell it starts in.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<Cell>,
    /// Line: the cell it ends in, which is filled too.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<Cell>,
    /// Line: "round" (default), or "box" for a slanted bar with flat sides and ends, such as a
    /// pistol grip.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub section: Option<Section>,
    /// Line: how thick. Default 1. Round: 1 to 32. Box: a number or [width, height], 1 to 255,
    /// measured straight across the line's longest axis: for a line mostly along z they are x
    /// and y, along y they are x and z, along x they are y and z.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thickness: Option<Thickness>,
    /// Mirror planes, for example {"x": 8}. A plane lies between cells: the middle of a
    /// model filling x 0 to 16 is 8. A half, such as 8.5, is the middle of a cell.
    #[serde(default, skip_serializing_if = "Mirror::is_none")]
    pub mirror: Mirror,
    /// Place the shape several times in a row, for example {"count": 4, "step": [0, 2, 0]}.
    /// Mirroring reflects the whole row.
    #[serde(default, skip_serializing_if = "Repeat::is_none")]
    pub repeat: Repeat,
    /// Voxels: every cell, as [[x, y, z], ...].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cells: Option<Vec<Cell>>,
}

/// More, or less, of a shape on one side.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct Grow {
    /// The side that moves.
    pub side: Direction,
    /// How many voxels outwards; negative is inwards.
    pub by: i32,
}

/// Changes to a shape: only the fields given change.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ShapePatch {
    /// The shape to change.
    pub id: String,
    /// Rename it.
    pub new_id: Option<String>,
    /// Turn it into another kind, keeping the fields both have.
    pub kind: Option<Kind>,
    /// "add", "cut" or "recolor".
    pub mode: Option<Mode>,
    /// Name of a palette colour.
    pub color: Option<String>,
    /// New weather, replacing all of the old; {} takes it off.
    pub weather: Option<Weather>,
    /// New lowest corner [x, y, z].
    pub at: Option<Cell>,
    /// New [width (x), depth (y), height (z)].
    pub size: Option<Cell>,
    /// Cylinder: the axis its length runs along.
    pub axis: Option<Axis>,
    /// Cone: where the tip points. Wedge: the side it thins out towards.
    pub direction: Option<Direction>,
    /// Wedge: the side left whole.
    pub flat: Option<Direction>,
    /// Line: the cell it starts in.
    pub from: Option<Cell>,
    /// Line: the cell it ends in.
    pub to: Option<Cell>,
    /// Line: "round" or "box".
    pub section: Option<Section>,
    /// Line: how thick; a number, or [width, height] with section "box".
    pub thickness: Option<Thickness>,
    /// New mirror planes, replacing all the old ones; {} turns mirroring off.
    pub mirror: Option<Mirror>,
    /// New repeat, as {"count": 4, "step": [0, 2, 0]}; a count of 1 turns it off.
    pub repeat: Option<Repeat>,
    /// Voxels: every cell, replacing the old ones.
    pub cells: Option<Vec<Cell>>,
    /// Make it longer on one side only, for example {"side": "+y", "by": 2}. Negative shortens.
    /// Not for lines and voxels.
    pub grow: Option<Grow>,
    /// Move the shape by [x, y, z], after the other changes. Mirror planes stay put.
    pub move_by: Option<Cell>,
}

impl ShapeSpec {
    /// The placing fields that were given, by name.
    fn given(&self) -> Vec<&'static str> {
        let fields = [
            ("at", self.at.is_some()),
            ("size", self.size.is_some()),
            ("axis", self.axis.is_some()),
            ("direction", self.direction.is_some()),
            ("flat", self.flat.is_some()),
            ("from", self.from.is_some()),
            ("to", self.to.is_some()),
            ("section", self.section.is_some()),
            ("thickness", self.thickness.is_some()),
            ("cells", self.cells.is_some()),
        ];
        let given = fields.into_iter().filter(|(_, given)| *given);
        given.map(|(name, _)| name).collect()
    }

    /// Drop the fields that this kind and mode have no use for.
    fn trim(&mut self) {
        fn keep<T>(kind: Kind, name: &str, field: &mut Option<T>) {
            if !kind.uses(name) {
                *field = None;
            }
        }
        let kind = self.kind;
        keep(kind, "at", &mut self.at);
        keep(kind, "size", &mut self.size);
        keep(kind, "axis", &mut self.axis);
        keep(kind, "direction", &mut self.direction);
        keep(kind, "flat", &mut self.flat);
        keep(kind, "from", &mut self.from);
        keep(kind, "to", &mut self.to);
        keep(kind, "section", &mut self.section);
        keep(kind, "thickness", &mut self.thickness);
        keep(kind, "cells", &mut self.cells);
        if self.mode == Mode::Cut {
            self.color = None;
            self.weather = Weather::default();
        }
    }

    fn geometry(&self) -> Result<Geometry> {
        let kind = self.kind;
        let (needed, optional) = kind.fields();
        let given = self.given();
        let missing: Vec<_> = needed.iter().filter(|name| !given.contains(name)).collect();
        let extra: Vec<_> = given.iter().filter(|name| !kind.uses(name)).collect();
        if !missing.is_empty() || !extra.is_empty() {
            let mut message = format!("a {} needs {}", kind.name(), list(needed));
            if !optional.is_empty() {
                message += &format!(", and may have {}", list(optional));
            }
            if !missing.is_empty() {
                message += &format!("; missing: {}", list(missing));
            }
            if !extra.is_empty() {
                message += &format!("; not used by this kind: {}", list(extra));
            }
            return Err(Error::invalid(message));
        }

        let block = Block {
            at: self.at.unwrap_or_default(),
            size: self.size.unwrap_or_default(),
        };
        Ok(match kind {
            Kind::Box => Geometry::Box(block),
            Kind::Sphere => Geometry::Sphere(block),
            Kind::Cylinder => Geometry::Cylinder {
                block,
                axis: self.axis.unwrap_or(Axis::Z),
            },
            Kind::Cone => Geometry::Cone {
                block,
                direction: self.direction.unwrap_or(Direction::PlusZ),
            },
            Kind::Wedge => Geometry::Wedge {
                block,
                direction: self.direction.unwrap_or(Direction::PlusX),
                flat: self.flat.unwrap_or(Direction::MinusZ),
            },
            Kind::Line => Geometry::Line {
                from: self.from.unwrap_or_default(),
                to: self.to.unwrap_or_default(),
                section: self.section.unwrap_or_default(),
                thickness: self.thickness.unwrap_or_default().0,
            },
            Kind::Voxels => {
                // Sorted, so the same cells always make the same file.
                let mut cells = self.cells.clone().unwrap_or_default();
                cells.sort_unstable();
                cells.dedup();
                Geometry::Voxels { cells }
            }
        })
    }
}

impl TryFrom<ShapeSpec> for Shape {
    type Error = Error;

    fn try_from(spec: ShapeSpec) -> Result<Self> {
        let place = |id: &Option<String>| match id {
            Some(id) => format!("shape {id:?}"),
            None => format!("new {}", spec.kind.name()),
        };
        if spec.part.is_some() {
            return Err(Error::invalid(
                "a shape in a file has no `part`: it is in the part that lists it",
            )
            .within(place(&spec.id)));
        }
        let shape = spec.geometry().and_then(|geometry| {
            let shape = Self {
                id: spec.id.clone().unwrap_or_default(),
                mode: spec.mode,
                color: spec.color.clone(),
                weather: spec.weather.clone(),
                mirror: spec.mirror,
                repeat: spec.repeat,
                geometry,
            };
            shape.check().map(|()| shape)
        });
        shape.map_err(|error| error.within(place(&spec.id)))
    }
}

impl From<Shape> for ShapeSpec {
    fn from(shape: Shape) -> Self {
        let kind = match shape.geometry {
            Geometry::Box(_) => Kind::Box,
            Geometry::Sphere(_) => Kind::Sphere,
            Geometry::Cylinder { .. } => Kind::Cylinder,
            Geometry::Cone { .. } => Kind::Cone,
            Geometry::Wedge { .. } => Kind::Wedge,
            Geometry::Line { .. } => Kind::Line,
            Geometry::Voxels { .. } => Kind::Voxels,
        };
        let mut spec = Self {
            id: Some(shape.id),
            part: None,
            kind,
            mode: shape.mode,
            color: shape.color,
            weather: shape.weather,
            at: None,
            size: None,
            axis: None,
            direction: None,
            flat: None,
            from: None,
            to: None,
            section: None,
            thickness: None,
            mirror: shape.mirror,
            repeat: shape.repeat,
            cells: None,
        };
        let mut place = |block: Block| {
            spec.at = Some(block.at);
            spec.size = Some(block.size);
        };
        match shape.geometry {
            Geometry::Box(block) | Geometry::Sphere(block) => place(block),
            Geometry::Cylinder { block, axis } => {
                place(block);
                spec.axis = Some(axis);
            }
            Geometry::Cone { block, direction } => {
                place(block);
                spec.direction = Some(direction);
            }
            Geometry::Wedge {
                block,
                direction,
                flat,
            } => {
                place(block);
                spec.direction = Some(direction);
                spec.flat = Some(flat);
            }
            Geometry::Line {
                from,
                to,
                section,
                thickness,
            } => {
                spec.from = Some(from);
                spec.to = Some(to);
                // Left out when round, as before there was a choice.
                spec.section = Some(section).filter(|section| *section != Section::Round);
                spec.thickness = Some(Thickness(thickness));
            }
            Geometry::Voxels { cells } => spec.cells = Some(cells),
        }
        spec
    }
}

impl ShapePatch {
    /// A patch that changes nothing yet.
    pub fn of(id: &str) -> Self {
        Self {
            id: id.to_owned(),
            new_id: None,
            kind: None,
            mode: None,
            color: None,
            weather: None,
            at: None,
            size: None,
            axis: None,
            direction: None,
            flat: None,
            from: None,
            to: None,
            section: None,
            thickness: None,
            mirror: None,
            repeat: None,
            cells: None,
            grow: None,
            move_by: None,
        }
    }

    pub fn is_empty(&self) -> bool {
        *self == Self::of(&self.id)
    }

    /// The shape with these changes made.
    pub fn apply(&self, shape: &Shape) -> Result<Shape> {
        let mut spec = ShapeSpec::from(shape.clone());
        spec.kind = self.kind.unwrap_or(spec.kind);
        spec.mode = self.mode.unwrap_or(spec.mode);
        // What the old kind or mode needed goes quietly; what the patch itself says must fit.
        spec.trim();

        fn set<T: Clone>(old: &mut Option<T>, new: &Option<T>) {
            if new.is_some() {
                old.clone_from(new);
            }
        }
        set(&mut spec.id, &self.new_id);
        set(&mut spec.color, &self.color);
        if let Some(weather) = &self.weather {
            spec.weather.clone_from(weather);
        }
        set(&mut spec.at, &self.at);
        set(&mut spec.size, &self.size);
        set(&mut spec.axis, &self.axis);
        set(&mut spec.direction, &self.direction);
        set(&mut spec.flat, &self.flat);
        set(&mut spec.from, &self.from);
        set(&mut spec.to, &self.to);
        set(&mut spec.section, &self.section);
        set(&mut spec.thickness, &self.thickness);
        set(&mut spec.cells, &self.cells);
        spec.mirror = self.mirror.unwrap_or(spec.mirror);
        spec.repeat = self.repeat.unwrap_or(spec.repeat);

        let mut changed = Shape::try_from(spec)?;
        let mut place = || {
            if let Some(Grow { side, by }) = self.grow {
                changed.geometry.grow(side, by)?;
            }
            if let Some(offset) = self.move_by {
                changed.geometry.move_by(offset);
            }
            changed.check()
        };
        place().map_err(|error| error.within(format!("shape {:?}", self.id)))?;
        Ok(changed)
    }
}
