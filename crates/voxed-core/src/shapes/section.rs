//! What a line looks like cut across: round, or a rectangle.

use std::borrow::Cow;
use std::fmt;

use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::de::{self, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
#[schemars(inline)]
pub enum Section {
    /// A ball drawn along the line.
    #[default]
    Round,
    /// The same upright rectangle in every slice along the line's longest axis, so sides and
    /// ends come out flat.
    Box,
}

/// Written as one number when both sides are equal, otherwise as [width, height].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Thickness(pub [i32; 2]);

impl Default for Thickness {
    fn default() -> Self {
        Self([1; 2])
    }
}

impl Serialize for Thickness {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let [width, height] = self.0;
        if width == height {
            return width.serialize(serializer);
        }
        self.0.serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for Thickness {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(ThicknessVisitor)
    }
}

struct ThicknessVisitor;

impl ThicknessVisitor {
    fn whole<E: de::Error>(value: impl TryInto<i32> + fmt::Display + Copy) -> Result<Thickness, E> {
        let side = value
            .try_into()
            .map_err(|_| E::custom(format!("{value} is too large")))?;
        Ok(Thickness([side; 2]))
    }
}

impl<'de> Visitor<'de> for ThicknessVisitor {
    type Value = Thickness;

    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("a whole number, or [width, height] for a line with section \"box\"")
    }

    fn visit_i64<E: de::Error>(self, value: i64) -> Result<Thickness, E> {
        Self::whole(value)
    }

    fn visit_u64<E: de::Error>(self, value: u64) -> Result<Thickness, E> {
        Self::whole(value)
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut items: A) -> Result<Thickness, A::Error> {
        let mut sides = Vec::new();
        while let Some(side) = items.next_element::<i32>()? {
            sides.push(side);
        }
        let count = sides.len();
        let sides = sides.try_into();
        sides
            .map(Thickness)
            .map_err(|_| de::Error::invalid_length(count, &self))
    }
}

impl JsonSchema for Thickness {
    fn inline_schema() -> bool {
        true
    }

    fn schema_name() -> Cow<'static, str> {
        "Thickness".into()
    }

    fn json_schema(_: &mut SchemaGenerator) -> Schema {
        json_schema!({"anyOf": [
            {"type": "integer"},
            {"type": "array", "items": {"type": "integer"}, "minItems": 2, "maxItems": 2}
        ]})
    }
}
