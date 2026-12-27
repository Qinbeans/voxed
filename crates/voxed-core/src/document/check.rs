//! Everything that must hold however a project came about: an edit, or a file somebody changed
//! by hand.

use std::collections::HashSet;

use super::point::check_position;
use super::{Clip, Part, Pose, Project, check_name};
use crate::config::limits::{
    MAX_CLIPS, MAX_KEYS, MAX_PAINTED_CELLS, MAX_PARTS, MAX_POINTS, MAX_POSES, MAX_SHAPES, MAX_WORK,
};
use crate::error::{Error, Result, list};

impl Project {
    pub fn check(&self) -> Result<()> {
        check_name("project", &self.name)?;
        self.palette.check()?;
        self.check_parts()?;
        self.check_points()?;
        self.check_tree()?;
        self.check_poses()?;
        self.check_clips()?;
        self.check_shapes()
    }

    fn check_parts(&self) -> Result<()> {
        if !(1..=MAX_PARTS).contains(&self.parts.len()) {
            return Err(Error::too_large(format!(
                "a project has 1 to {MAX_PARTS} parts, not {}",
                self.parts.len()
            )));
        }
        let mut names = HashSet::new();
        for part in &self.parts {
            check_name("part", &part.name)?;
            if !names.insert(part.name.as_str()) {
                return Err(taken("parts", &part.name));
            }
        }
        Ok(())
    }

    fn check_points(&self) -> Result<()> {
        let count = self.points().count();
        if count > MAX_POINTS {
            return Err(Error::too_large(format!(
                "a project holds at most {MAX_POINTS} points, not {count}"
            )));
        }
        for part in &self.parts {
            let within = |error: Error| error.within(format!("part {:?}", part.name));
            let mut names = HashSet::new();
            for point in &part.points {
                point.check().map_err(within)?;
                if !names.insert(point.name.as_str()) {
                    return Err(within(taken("points", &point.name)));
                }
            }
            if let Some(joint) = part.joint {
                check_position(joint).map_err(|error| within(error.within("joint")))?;
            }
            if let Some(mount) = &part.mount {
                check_name("point", &mount.point).map_err(within)?;
                check_position(mount.position).map_err(|error| within(error.within("mount")))?;
            }
        }
        Ok(())
    }

    /// One root, and every other part on a point that is there.
    fn check_tree(&self) -> Result<()> {
        for part in &self.parts {
            self.check_seat(part)
                .map_err(|error| error.within(format!("part {:?}", part.name)))?;
        }
        let named = |keep: &dyn Fn(usize, &Part) -> bool| -> Vec<&str> {
            let parts = self.parts.iter().enumerate();
            let kept = parts.filter(|(number, part)| keep(*number, part));
            kept.map(|(_, part)| part.name.as_str()).collect()
        };
        let roots = named(&|_, part| part.on.is_none());
        if roots.len() > 1 {
            return Err(Error::invalid(format!(
                "{} sit on nothing, and only one part may: give the others `on`, a part and one \
                 of its points",
                list(roots)
            )));
        }
        let held = self.branch(self.root()?);
        if held.len() < self.parts.len() {
            let loose = named(&|number, _| !held.contains(&number));
            return Err(Error::invalid(format!(
                "{} sit on each other in a circle: every part must lead to the one that sits on \
                 nothing",
                list(loose)
            )));
        }
        Ok(())
    }

    /// Whether what it sits on is there.
    pub fn check_seat(&self, part: &Part) -> Result<()> {
        let Some(seat) = &part.on else {
            return Ok(());
        };
        if part.mount.is_some() {
            return Err(Error::invalid(
                "mount is only for the part that sits on nothing; this one's is the point it \
                 sits on",
            ));
        }
        let parent = self.part(&seat.part)?;
        if parent.point(&seat.point).is_none() {
            let points = parent.points.iter().map(|point| &point.name);
            return Err(Error::not_found(format!(
                "part {:?} has no point called {:?} to sit on; it has: {}. Make one with \
                 set_point",
                parent.name,
                seat.point,
                list(points)
            )));
        }
        Ok(())
    }

    fn check_poses(&self) -> Result<()> {
        if self.poses.len() > MAX_POSES {
            return Err(Error::too_large(format!(
                "a project holds at most {MAX_POSES} poses, not {}",
                self.poses.len()
            )));
        }
        for (name, pose) in &self.poses {
            check_name("pose", name)?;
            self.check_pose(pose)
                .map_err(|error| error.within(format!("pose {name:?}")))?;
        }
        Ok(())
    }

    pub fn check_pose(&self, pose: &Pose) -> Result<()> {
        for (part, stand) in pose {
            self.part(part)?;
            stand
                .check()
                .map_err(|error| error.within(format!("part {part:?}")))?;
        }
        Ok(())
    }

    fn check_clips(&self) -> Result<()> {
        let tracks = self.clips.values().flat_map(|clip| clip.tracks.values());
        let keys: usize = tracks.map(Vec::len).sum();
        if self.clips.len() > MAX_CLIPS || keys > MAX_KEYS {
            return Err(Error::too_large(format!(
                "a project holds at most {MAX_CLIPS} clips with {MAX_KEYS} keys, not {} with \
                 {keys}",
                self.clips.len()
            )));
        }
        for (name, clip) in &self.clips {
            check_name("clip", name)?;
            self.check_clip(clip)
                .map_err(|error| error.within(format!("clip {name:?}")))?;
        }
        Ok(())
    }

    pub fn check_clip(&self, clip: &Clip) -> Result<()> {
        for part in clip.tracks.keys() {
            self.part(part)?;
        }
        clip.check()
    }

    fn check_shapes(&self) -> Result<()> {
        let count = self.shapes().count();
        if count > MAX_SHAPES {
            return Err(Error::too_large(format!(
                "a project holds at most {MAX_SHAPES} shapes, not {count}"
            )));
        }
        let mut ids = HashSet::new();
        let (mut painted, mut work) = (0, 0);
        for shape in self.shapes() {
            check_name("shape", &shape.id)?;
            if !ids.insert(shape.id.as_str()) {
                return Err(taken("shapes", &shape.id));
            }
            if let Some(color) = &shape.color {
                self.palette
                    .index(color)
                    .map_err(|error| error.within(format!("shape {:?}", shape.id)))?;
            }
            painted += shape.geometry.painted_cells();
            work += shape.work();
        }
        if painted > MAX_PAINTED_CELLS {
            return Err(Error::too_large(format!(
                "a project holds at most {MAX_PAINTED_CELLS} painted voxels, not {painted}; use \
                 boxes and other shapes for large areas"
            )));
        }
        if work > MAX_WORK {
            return Err(Error::too_large(format!(
                "the shapes cover {work} cells between them, overlaps, repeats and mirrored \
                 copies included; the most allowed is {MAX_WORK}. Make the largest shapes smaller"
            )));
        }
        Ok(())
    }
}

fn taken(what: &str, name: &str) -> Error {
    Error::conflict(format!(
        "two {what} are called {name:?}; every name must be different"
    ))
}
