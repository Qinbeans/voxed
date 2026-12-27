//! The server itself. Its tools are in `tools`, one file per group.

use std::sync::{Arc, Mutex, PoisonError};

use rmcp::handler::server::router::tool::ToolRouter;
use rmcp::model::{CallToolResult, ContentBlock, Implementation, ServerCapabilities, ServerConfig};
use rmcp::{ServerHandler, tool_handler};
use serde::Serialize;
use voxed_core::operations::Operation;
use voxed_core::session::Session;
use voxed_core::{Error, Result};

const INSTRUCTIONS: &str = "\
VoxEd makes voxel models from a list of shapes. Shapes are applied in order: each one adds, cuts \
or recolors, and later ones win. Coordinates are whole voxels: x right, y away from the viewer, \
z up. Cell n fills n to n+1, so a box at [0,0,0] of size [16,16,12] covers x 0..16.\n\
Start with create_project or open_project. Add shapes, giving each an id you will remember; \
call capture often and look at the picture; correct with edit_shape rather than starting again. \
Use batch to send many changes at once: they are applied together or not at all, and undone as \
one step. Colors are palette names: describe_project lists them. Name the places the game \
needs, such as a grip or a muzzle, with set_point. Work is only kept by \
save_project; export writes the .vox for the game. File paths are relative to the server's \
folder.";

#[derive(Clone)]
pub struct VoxedMcp {
    session: Arc<Mutex<Session>>,
    tool_router: ToolRouter<Self>,
}

impl VoxedMcp {
    pub fn new(session: Session) -> Self {
        Self {
            session: Arc::new(Mutex::new(session)),
            tool_router: Self::project_tools()
                + Self::shape_tools()
                + Self::voxel_tools()
                + Self::color_tools()
                + Self::point_tools()
                + Self::history_tools()
                + Self::picture_tools()
                + Self::export_tools(),
        }
    }

    /// Run something on the session, and return its answer or its error to the agent.
    pub fn answer<T: Serialize>(
        &self,
        work: impl FnOnce(&mut Session) -> Result<T>,
    ) -> CallToolResult {
        let done = self.with_session(work).and_then(|value| {
            serde_json::to_value(value)
                .map_err(|error| Error::file(format!("cannot write the answer: {error}")))
        });
        done.map_or_else(|error| failure(&error), CallToolResult::structured)
    }

    pub fn operate(&self, operations: &[Operation]) -> CallToolResult {
        self.answer(|session| session.apply(operations))
    }

    /// A session is only ever replaced whole, so one left by a panic is still sound.
    pub fn with_session<T>(&self, work: impl FnOnce(&mut Session) -> T) -> T {
        work(&mut self.session.lock().unwrap_or_else(PoisonError::into_inner))
    }
}

pub fn failure(error: &Error) -> CallToolResult {
    CallToolResult::error(vec![ContentBlock::text(error.to_string())])
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for VoxedMcp {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new("voxed", env!("CARGO_PKG_VERSION")))
            .with_instructions(INSTRUCTIONS)
    }
}
