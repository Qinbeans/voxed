//! What each command does.

mod project;

use voxed_core::Result;
use voxed_core::export::Choice;

use crate::cli::Command;

pub fn run(command: Command) -> Result<()> {
    match command {
        Command::Mcp { root } => voxed_mcp::stdio::serve(&root),
        Command::Describe { project } => project::describe(&project),
        Command::Capture {
            project,
            output,
            picture,
            look,
        } => project::capture(&project, &output, &picture.into(), &look.into()),
        Command::Parts {
            project,
            pose,
            details,
        } => project::parts(&project, pose, details),
        Command::Check {
            project,
            part,
            voxel_metres,
        } => project::check(&project, part.as_deref(), voxel_metres),
        Command::SavePart {
            project,
            part,
            output,
            with_attached,
            overwrite,
        } => project::save_part(&project, &part, &output, with_attached, overwrite),
        Command::Export {
            project,
            output,
            part,
            separate,
        } => {
            let choice = match part {
                Some(part) => Choice::Part(part),
                None if separate => Choice::Separate,
                None => Choice::Whole,
            };
            project::export(&project, &output, &choice)
        }
    }
}
