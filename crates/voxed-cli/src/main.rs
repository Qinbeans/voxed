//! `voxed`: VoxEd without a window. An MCP server for agents, and commands to look at and
//! export projects.
//!
//! Exit codes: 0 ok, 1 the command failed (why is on stderr), 2 wrong usage.

mod cli;
mod commands;
mod mcp;

use std::process::ExitCode;

use clap::Parser as _;

fn main() -> ExitCode {
    let cli = cli::Cli::parse();
    match commands::run(cli.command) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("voxed: {error}");
            ExitCode::FAILURE
        }
    }
}
