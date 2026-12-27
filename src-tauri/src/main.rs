//! VoxEd's window: `voxed-app [PROJECT.voxed.json]`.

use std::path::PathBuf;
use std::process::ExitCode;

fn main() -> ExitCode {
    let given = std::env::args_os().nth(1).map(PathBuf::from);
    match voxed_app::first_session(given.as_deref()) {
        Ok(session) => {
            voxed_app::run(session);
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("voxed-app: {error}");
            ExitCode::FAILURE
        }
    }
}
