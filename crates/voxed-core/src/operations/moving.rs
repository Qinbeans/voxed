//! Moving a part together with everything on it.

use crate::document::{Position, Project};
use crate::error::{Error, Result};
use crate::shapes::Cell;

/// From one place to another, in whole voxels: shapes cannot move by halves.
pub fn whole_step(from: Position, to: Position) -> Result<Cell> {
    let step: [f64; 3] = std::array::from_fn(|i| to[i] - from[i]);
    if step.iter().any(|n| n.fract() != 0.0) {
        return Err(Error::invalid(format!(
            "the point moves by {step:?}, and what sits on it can only follow by whole voxels: \
             choose a place that is whole voxels away, or use carry: false to leave the parts \
             where they are"
        )));
    }
    Ok(step.map(|n| n as i32))
}

/// Move a part's shapes, points, joint and mount, and the same of all it carries.
pub fn carry(project: &mut Project, part: usize, step: Cell) -> Result<()> {
    if step == [0; 3] {
        return Ok(());
    }
    let shift = |position: &mut Position| {
        for (value, by) in position.iter_mut().zip(step) {
            *value += f64::from(by);
        }
    };
    for number in project.branch(part) {
        let part = &mut project.parts[number];
        for shape in &mut part.shapes {
            shape.move_whole(step);
            shape
                .check()
                .map_err(|error| error.within(format!("shape {:?}", shape.id)))?;
        }
        part.points
            .iter_mut()
            .for_each(|point| shift(&mut point.position));
        part.joint.iter_mut().for_each(shift);
        if let Some(mount) = &mut part.mount {
            shift(&mut mount.position);
        }
    }
    Ok(())
}
