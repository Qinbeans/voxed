//! What is different between two states of a project, for telling and showing somebody else.

use serde::Serialize;

use super::Project;
use crate::shapes::Shape;

/// Shapes by id. A renamed one is only in `renamed`, even when it also changed.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Difference {
    pub added: Vec<String>,
    pub changed: Vec<String>,
    pub removed: Vec<String>,
    /// Old name and new name.
    pub renamed: Vec<(String, String)>,
    /// The same shapes in another order.
    pub reordered: bool,
    pub palette: bool,
    pub points: bool,
}

impl Difference {
    pub fn between(before: &Project, after: &Project) -> Self {
        let old: Vec<&Shape> = before.shapes().collect();
        let new: Vec<&Shape> = after.shapes().collect();
        let in_old = |id: &str| old.iter().position(|shape| shape.id == id);
        let in_new = |id: &str| new.iter().any(|shape| shape.id == id);

        let mut difference = Self {
            palette: before.palette != after.palette,
            points: before.points != after.points,
            ..Self::default()
        };
        let mut kept = Vec::new();
        for (place, shape) in new.iter().enumerate() {
            if let Some(was) = in_old(&shape.id) {
                kept.push(was);
                if old[was] != *shape {
                    difference.changed.push(shape.id.clone());
                }
                continue;
            }
            // In the place of one that is gone, and nothing was added or removed: renamed.
            let gone = old.get(place).filter(|was| !in_new(&was.id));
            match gone.filter(|was| old.len() == new.len() && was.geometry == shape.geometry) {
                Some(was) => {
                    let names = (was.id.clone(), shape.id.clone());
                    difference.renamed.push(names);
                }
                None => difference.added.push(shape.id.clone()),
            }
        }
        difference.reordered = !kept.is_sorted();
        let gone = old.iter().filter(|shape| !in_new(&shape.id));
        difference.removed = gone
            .filter(|shape| !difference.renamed.iter().any(|(was, _)| *was == shape.id))
            .map(|shape| shape.id.clone())
            .collect();
        difference
    }

    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    /// In words, such as "added lid and base", for an agent. Long lists are cut short.
    pub fn describe(&self) -> String {
        let shapes = [
            ("added", &self.added),
            ("changed", &self.changed),
            ("removed", &self.removed),
        ];
        let mut told: Vec<String> = shapes
            .into_iter()
            .filter(|(_, ids)| !ids.is_empty())
            .map(|(verb, ids)| format!("{verb} {}", crate::error::list(ids)))
            .collect();
        let renamed = self.renamed.iter();
        told.extend(renamed.map(|(old, new)| format!("renamed {old} to {new}")));
        let rest = [
            (self.reordered, "changed the order of the shapes"),
            (self.palette, "changed the palette"),
            (self.points, "changed the points"),
        ];
        told.extend(rest.iter().filter(|(is, _)| *is).map(|(_, t)| (*t).into()));
        told.join("; ")
    }
}
