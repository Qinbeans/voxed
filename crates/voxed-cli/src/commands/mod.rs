//! What each command does.

mod project;

use voxed_core::Result;

use crate::cli::Command;
use crate::mcp;

pub fn run(command: Command) -> Result<()> {
    match command {
        Command::Mcp { root } => mcp::serve(&root),
        Command::Describe { project } => project::describe(&project),
        Command::Capture {
            project,
            output,
            picture,
        } => project::capture(&project, &output, &picture.into()),
        Command::Export { project, output } => project::export(&project, &output),
    }
}
