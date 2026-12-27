//! Changing the palette. Shapes name their colours, so they follow every change.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::document::{PaletteColor, Project, Rgb};
use crate::error::{Error, Result, list};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SetPalette {
    /// Colours to add, or to change where the name is already there.
    pub colors: Vec<PaletteColor>,
    /// true: these become the whole palette. false (default): the others stay.
    #[serde(default)]
    pub replace: bool,
}

/// Give color, new_name or both.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EditColor {
    /// The palette colour to change.
    pub name: String,
    /// Its new colour as #rrggbb. Every shape using it changes.
    pub color: Option<Rgb>,
    /// Its new name. Shapes using it are updated.
    pub new_name: Option<String>,
}

pub fn set(project: &mut Project, set: &SetPalette) -> Result<()> {
    if set.colors.is_empty() {
        return Err(Error::invalid(
            "colors is empty: give at least one {name, color}",
        ));
    }
    if set.replace {
        let keeps = |name: &str| set.colors.iter().any(|color| color.name == name);
        let used = project.shapes().filter_map(|shape| {
            let color = shape.colors().find(|color| !keeps(color))?;
            Some(format!("{color:?} (shape {:?})", shape.id))
        });
        let lost: Vec<String> = used.collect();
        if !lost.is_empty() {
            return Err(Error::conflict(format!(
                "the new palette leaves out colours that are in use: {}. Include them, or \
                 give those shapes other colours first",
                list(lost)
            )));
        }
        project.palette.colors.clone_from(&set.colors);
        return Ok(());
    }
    for color in &set.colors {
        let colors = &mut project.palette.colors;
        match colors.iter_mut().find(|have| have.name == color.name) {
            Some(have) => have.color = color.color,
            None => colors.push(color.clone()),
        }
    }
    Ok(())
}

pub fn edit(project: &mut Project, edit: &EditColor) -> Result<()> {
    let position = project.palette.position(&edit.name)?;
    if edit.color.is_none() && edit.new_name.is_none() {
        return Err(Error::invalid(format!(
            "nothing to change on colour {:?}: give color, new_name or both",
            edit.name
        )));
    }
    if let Some(color) = edit.color {
        project.palette.colors[position].color = color;
    }
    if let Some(new_name) = &edit.new_name {
        project.palette.colors[position].name.clone_from(new_name);
        for shape in project.shapes_mut() {
            for color in shape.colors_mut().filter(|color| **color == edit.name) {
                color.clone_from(new_name);
            }
        }
    }
    Ok(())
}
