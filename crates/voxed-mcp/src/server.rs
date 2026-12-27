//! The server itself. Its tools are in `tools`, one file per group.

use std::sync::Arc;

use rmcp::handler::server::router::tool::ToolRouter;
use rmcp::model::{CallToolResult, ContentBlock, Implementation, ServerCapabilities, ServerConfig};
use rmcp::{ServerHandler, tool_handler};
use serde::Serialize;
use voxed_core::editor::Author;
use voxed_core::operations::Operation;
use voxed_core::session::Session;
use voxed_core::{Error, Result};

use crate::shared::Shared;

const ABOUT: &str = "\
VoxEd makes voxel models from a list of shapes. Shapes are applied in order: each one adds, cuts \
or recolors, and later ones win. Coordinates are whole voxels: x right, y away from the viewer, \
z up. Cell n fills n to n+1, so a box at [0,0,0] of size [16,16,12] covers x 0..16.\n";

const ALONE: &str = "\
Start with create_project or open_project. Use batch to send many changes at once: they are \
applied together or not at all, and undone as one step. ";

const WATCHED: &str = "\
A person has a project open in VoxEd's window. You work on that same project: they see each \
change the moment you make it, and may edit too. Start with describe_project and list_shapes. \
Work the way one would to show somebody: one part at a time, in single calls or in one batch \
per part. An answer may have `meanwhile`: what the person did since your last call. Respect \
it. Their steps are not yours to undo, and unsaved work cannot be discarded. ";

const REST: &str = "\
Give each shape an id you will remember; call capture often and look at the picture; correct \
with edit_shape rather than starting again. Colors are palette names: describe_project lists \
them. Name the places the game needs, such as a grip or a muzzle, with set_point. A model whose \
pieces move or are swapped has parts: name the point a piece sits on, then add_part. \
save_part puts one in a file of its own, and exchange_part swaps another in. \
set_clip makes parts move over time. Before you are done, check finds loose voxels and unused \
colors and counts triangles. Work is only \
kept by save_project; export writes the .vox for the game. File paths are relative to the \
project's folder.";

#[derive(Clone)]
pub struct VoxedMcp {
    shared: Arc<Shared>,
    tool_router: ToolRouter<Self>,
}

impl VoxedMcp {
    pub fn new(shared: Arc<Shared>) -> Self {
        Self {
            shared,
            tool_router: Self::project_tools()
                + Self::shape_tools()
                + Self::voxel_tools()
                + Self::color_tools()
                + Self::point_tools()
                + Self::part_tools()
                + Self::clip_tools()
                + Self::history_tools()
                + Self::picture_tools()
                + Self::check_tools()
                + Self::export_tools(),
        }
    }

    /// Look something up for the agent.
    pub fn answer<T: Serialize>(
        &self,
        work: impl FnOnce(&mut Session) -> Result<T>,
    ) -> CallToolResult {
        self.report(self.shared.with(work))
    }

    /// Change the project, and show it in the window.
    pub fn change<T: Serialize>(
        &self,
        tool: &'static str,
        work: impl FnOnce(&mut Session) -> Result<T>,
    ) -> CallToolResult {
        self.report(self.shared.by_agent(tool, &[], work))
    }

    pub fn operate<const N: usize>(
        &self,
        tool: &'static str,
        operations: [Operation; N],
    ) -> CallToolResult {
        self.operate_all(tool, operations.into())
    }

    pub fn operate_all(
        &self,
        tool: &'static str,
        mut operations: Vec<Operation>,
    ) -> CallToolResult {
        let loaded = self.shared.with(|session| session.load(&mut operations));
        self.report(loaded.and_then(|()| {
            let work = |session: &mut Session| session.apply(Author::Agent, &operations);
            self.shared.by_agent(tool, &operations, work)
        }))
    }

    /// Open another project. `work` is told whether it may discard unsaved changes.
    pub fn replace(
        &self,
        tool: &'static str,
        discard: bool,
        work: impl FnOnce(&mut Session, bool) -> Result<()>,
    ) -> CallToolResult {
        let opened = self
            .shared
            .opened_by_agent(tool, discard, |session, discard| {
                work(session, discard)?;
                session.describe()
            });
        self.report(opened)
    }

    pub fn shared(&self) -> &Shared {
        &self.shared
    }

    /// The answer or the error, with what the person did meanwhile.
    fn report<T: Serialize>(&self, done: Result<T>) -> CallToolResult {
        let value = done.and_then(|value| {
            serde_json::to_value(value)
                .map_err(|error| Error::file(format!("cannot write the answer: {error}")))
        });
        match value {
            Ok(mut value) => {
                if let Some(answer) = value.as_object_mut() {
                    let notes = self.shared.take_notes();
                    if !notes.is_empty() {
                        answer.insert("meanwhile".to_owned(), notes.into());
                    }
                }
                CallToolResult::structured(value)
            }
            Err(error) => failure(&error),
        }
    }
}

pub fn failure(error: &Error) -> CallToolResult {
    CallToolResult::error(vec![ContentBlock::text(error.to_string())])
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for VoxedMcp {
    fn get_info(&self) -> ServerConfig {
        let here = if self.shared.is_watched() {
            WATCHED
        } else {
            ALONE
        };
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new("voxed", env!("CARGO_PKG_VERSION")))
            .with_instructions(format!("{ABOUT}{here}{REST}"))
    }
}
