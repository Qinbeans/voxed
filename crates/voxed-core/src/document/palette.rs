//! The project's named colours, in the order a `.vox` file will number them.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{Rgb, check_name};
use crate::config::limits::MAX_COLORS;
use crate::config::starter_palette::STARTER_PALETTE;
use crate::error::{Error, Result, list};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PaletteColor {
    /// What shapes call it, such as "rust".
    pub name: String,
    /// The colour as #rrggbb.
    pub color: Rgb,
}

/// Shapes use colours by name, so changing one recolours everything that uses it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Palette {
    pub colors: Vec<PaletteColor>,
}

impl Palette {
    pub fn starter() -> Self {
        let colors = STARTER_PALETTE.map(|(name, rgb)| PaletteColor {
            name: name.to_owned(),
            color: Rgb(rgb),
        });
        Self {
            colors: colors.into(),
        }
    }

    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.colors.iter().map(|color| color.name.as_str())
    }

    pub fn position(&self, name: &str) -> Result<usize> {
        self.names().position(|have| have == name).ok_or_else(|| {
            Error::not_found(format!(
                "no colour called {name:?} in the palette, which has {}. Add colours with \
                 set_palette",
                list(self.names())
            ))
        })
    }

    /// The number a voxel of this colour carries: 1 to 255, as 0 means empty.
    pub fn index(&self, name: &str) -> Result<u8> {
        self.position(name).map(|position| position as u8 + 1)
    }

    pub fn rgb(&self, index: u8) -> [u8; 3] {
        let position = usize::from(index).wrapping_sub(1);
        self.colors
            .get(position)
            .map_or([255, 0, 255], |c| c.color.0)
    }

    pub fn check(&self) -> Result<()> {
        if !(1..=MAX_COLORS).contains(&self.colors.len()) {
            return Err(Error::too_large(format!(
                "a palette holds 1 to {MAX_COLORS} colours, not {}",
                self.colors.len()
            )));
        }
        for (at, color) in self.colors.iter().enumerate() {
            check_name("colour", &color.name)?;
            if self.names().take(at).any(|name| name == color.name) {
                return Err(Error::conflict(format!(
                    "two colours are called {:?}; every name must be different",
                    color.name
                )));
            }
        }
        Ok(())
    }
}
