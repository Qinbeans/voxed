//! A whole project, as saved.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::{Clip, Palette, Part, Point, Pose, Position};
use crate::error::{Error, Result, list};
use crate::shapes::{Anchor, Shape};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Project {
    pub name: String,
    pub palette: Palette,
    pub parts: Vec<Part>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub poses: BTreeMap<String, Pose>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub clips: BTreeMap<String, Clip>,
}

impl Project {
    pub fn new(name: &str) -> Result<Self> {
        let project = Self {
            name: name.to_owned(),
            palette: Palette::starter(),
            parts: vec![Part::default()],
            poses: BTreeMap::new(),
            clips: BTreeMap::new(),
        };
        project.check()?;
        Ok(project)
    }

    /// Part by part, each part's first to last.
    pub fn shapes(&self) -> impl Iterator<Item = &Shape> {
        self.parts.iter().flat_map(|part| &part.shapes)
    }

    pub fn shapes_mut(&mut self) -> impl Iterator<Item = &mut Shape> {
        self.parts.iter_mut().flat_map(|part| &mut part.shapes)
    }

    pub fn shape(&self, id: &str) -> Result<&Shape> {
        let (part, place) = self.locate(id)?;
        Ok(&self.parts[part].shapes[place])
    }

    /// Which part a shape is in, and its place there.
    pub fn locate(&self, id: &str) -> Result<(usize, usize)> {
        let find = |part: &Part| part.shapes.iter().position(|shape| shape.id == id);
        let mut parts = self.parts.iter().enumerate();
        parts
            .find_map(|(number, part)| Some((number, find(part)?)))
            .ok_or_else(|| {
                let ids = self.shapes().map(|shape| shape.id.as_str());
                Error::not_found(format!("no shape called {id:?}; there are: {}", list(ids)))
            })
    }

    /// Every point with its part.
    pub fn points(&self) -> impl Iterator<Item = (&Part, &Point)> {
        let parts = self.parts.iter();
        parts.flat_map(|part| part.points.iter().map(move |point| (part, point)))
    }

    pub fn part_index(&self, name: &str) -> Result<usize> {
        let found = self.parts.iter().position(|part| part.name == name);
        found.ok_or_else(|| {
            let names = self.parts.iter().map(|part| part.name.as_str());
            Error::not_found(format!(
                "no part called {name:?}; there are: {}",
                list(names)
            ))
        })
    }

    pub fn part(&self, name: &str) -> Result<&Part> {
        Ok(&self.parts[self.part_index(name)?])
    }

    /// The part everything else sits on, directly or through others.
    pub fn root(&self) -> Result<usize> {
        let root = self.parts.iter().position(|part| part.on.is_none());
        root.ok_or_else(|| Error::invalid("every part sits on another one; one must sit on none"))
    }

    /// The part a name means, where none means the root.
    pub fn part_or_root(&self, name: Option<&str>) -> Result<usize> {
        match name {
            Some(name) => self.part_index(name),
            None => self.root(),
        }
    }

    /// The point a part sits on: its part's place in the list, and the point.
    pub fn seat(&self, part: &Part) -> Option<(usize, &Point)> {
        let seat = part.on.as_ref()?;
        let parent = self.part_index(&seat.part).ok()?;
        Some((parent, self.parts[parent].point(&seat.point)?))
    }

    /// Where a part's own mount is, and how far it is turned from how it would be in a file of
    /// its own. `None` for a root that has none.
    pub fn anchor(&self, part: &Part) -> Option<Anchor> {
        let seat = self.seat(part);
        let seat = seat.map(|(_, point)| point.anchor());
        seat.or_else(|| Some((part.mount.as_ref()?.position, 0)))
    }

    /// What a part turns about.
    pub fn joint(&self, part: &Part) -> Position {
        let anchor = || self.anchor(part).map(|(position, _)| position);
        part.joint.or_else(anchor).unwrap_or_default()
    }

    /// The parts that sit directly on this one.
    pub fn attached<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a Part> {
        let on = move |part: &&Part| part.on.as_ref().is_some_and(|seat| seat.part == name);
        self.parts.iter().filter(on)
    }

    /// A part and everything on it, directly or through others, as places in the list. A part
    /// always comes before what sits on it.
    pub fn branch(&self, part: usize) -> Vec<usize> {
        let mut found = vec![part];
        let mut next = 0;
        while let Some(&part) = found.get(next) {
            let name = &self.parts[part].name;
            for (number, other) in self.parts.iter().enumerate() {
                let sits = other.on.as_ref().is_some_and(|seat| seat.part == *name);
                if sits && !found.contains(&number) {
                    found.push(number);
                }
            }
            next += 1;
        }
        found
    }

    pub fn clip(&self, name: &str) -> Result<&Clip> {
        self.clips.get(name).ok_or_else(|| {
            Error::not_found(format!(
                "no clip called {name:?}; there are: {}",
                list(self.clips.keys())
            ))
        })
    }

    /// Leave parts out of the poses and clips. Those that then say nothing go.
    pub fn retain_motion(&mut self, keep: impl Fn(&str) -> bool) {
        self.poses.retain(|_, pose| {
            pose.retain(|part, _| keep(part));
            !pose.is_empty()
        });
        self.clips.retain(|_, clip| {
            clip.tracks.retain(|part, _| keep(part));
            !clip.tracks.is_empty()
        });
    }

    pub fn pose(&self, name: &str) -> Result<&Pose> {
        self.poses.get(name).ok_or_else(|| {
            Error::not_found(format!(
                "no pose called {name:?}; there are: {}",
                list(self.poses.keys())
            ))
        })
    }
}
