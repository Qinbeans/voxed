//! Starting, opening, saving and describing a project.

use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::CallToolResult;
use rmcp::{tool, tool_router};
use schemars::JsonSchema;
use serde::Deserialize;

use crate::mcp::server::VoxedMcp;

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct CreateProject {
    /// File to save it in, ending in .voxed.json, such as "models/crate.voxed.json".
    file: String,
    /// The model's name. Default: the file's name.
    name: Option<String>,
    /// Allow replacing a project that is already there, once this one is saved.
    #[serde(default)]
    overwrite: bool,
    /// Throw away unsaved changes in the project that is open now.
    #[serde(default)]
    discard: bool,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct OpenProject {
    /// A .voxed.json file.
    file: String,
    /// Throw away unsaved changes in the project that is open now.
    #[serde(default)]
    discard: bool,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct SaveProject {
    /// Save under another name, ending in .voxed.json. Default: where it was opened or
    /// created.
    file: Option<String>,
    /// Replace the file even if it is another project or was changed by somebody else.
    #[serde(default)]
    overwrite: bool,
}

#[tool_router(router = project_tools, vis = "pub(in crate::mcp)")]
impl VoxedMcp {
    #[tool(
        description = "Start an empty project with a starter palette and make it the open one. The file is only written by save_project. Returns the project's description, palette included."
    )]
    fn create_project(&self, Parameters(args): Parameters<CreateProject>) -> CallToolResult {
        self.answer(|session| {
            session.create(
                &args.file,
                args.name.as_deref(),
                args.overwrite,
                args.discard,
            )?;
            session.describe()
        })
    }

    #[tool(description = "Open a saved project and make it the open one. Returns its description.")]
    fn open_project(&self, Parameters(args): Parameters<OpenProject>) -> CallToolResult {
        self.answer(|session| {
            session.open(&args.file, args.discard)?;
            session.describe()
        })
    }

    #[tool(
        description = "Write the open project to its file, as readable JSON. Refuses to replace a file that somebody else changed unless overwrite is true."
    )]
    fn save_project(&self, Parameters(args): Parameters<SaveProject>) -> CallToolResult {
        self.answer(|session| session.save(args.file.as_deref(), args.overwrite))
    }

    #[tool(
        description = "Describe the open project: file, unsaved changes, size and bounds in voxels, voxel and triangle counts, undo steps, and the palette with how much each color is used.",
        annotations(read_only_hint = true)
    )]
    fn describe_project(&self) -> CallToolResult {
        self.answer(|session| session.describe())
    }
}
