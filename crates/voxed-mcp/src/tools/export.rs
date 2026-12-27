//! Files for the game.

use rmcp::model::CallToolResult;
use rmcp::{tool, tool_router};
use schemars::JsonSchema;
use serde::Deserialize;
use voxed_core::export::Choice;
use voxed_core::{Error, Result};

use crate::parameters::Parameters;
use crate::server::VoxedMcp;

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Export {
    /// The file to write, ending in .vox. An existing one is replaced.
    file: String,
    /// Write only this part.
    part: Option<String>,
    /// Write every part to a file of its own, named NAME.PART.vox for a file NAME.vox.
    #[serde(default)]
    separate: bool,
}

impl Export {
    fn choice(&self) -> Result<Choice> {
        match (&self.part, self.separate) {
            (Some(_), true) => Err(Error::invalid(
                "give part or separate, but not both: separate writes every part",
            )),
            (Some(part), false) => Ok(Choice::Part(part.clone())),
            (None, true) => Ok(Choice::Separate),
            (None, false) => Ok(Choice::Whole),
        }
    }
}

#[tool_router(router = export_tools, vis = "pub(crate)")]
impl VoxedMcp {
    #[tool(
        description = "Write the model as a MagicaVoxel .vox file for the game, cropped to its voxels. Returns its size, and the offset: a project coordinate minus the offset is the coordinate in the file. Points go into NAME.points.json beside NAME.vox, in the file's cells. A project with several parts gives one .vox with a model for each, and NAME.rig.json, which says how they fit together, with their points, the poses and the clips. With separate, every part gets a .vox and a .rig.json of its own, and NAME.rig.json lists them all; with part, only that one is written, with the point it sits on as its mount."
    )]
    fn export(&self, Parameters(args): Parameters<Export>) -> CallToolResult {
        self.answer(|session| session.export(&args.file, &args.choice()?))
    }
}
