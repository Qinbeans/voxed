//! Parts moving over time.

use rmcp::model::CallToolResult;
use rmcp::{tool, tool_router};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::json;
use voxed_core::operations::{Operation, RemoveClip, SetClip};

use crate::parameters::Parameters;
use crate::server::VoxedMcp;

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ListClips {
    /// Only this clip.
    name: Option<String>,
}

#[tool_router(router = clip_tools, vis = "pub(crate)")]
impl VoxedMcp {
    #[tool(
        description = "Make a clip: parts moving over time, such as a reload or a stock that folds. Each part that moves has keys: when, and its turn and move as in a pose, both counted from how it is modelled. Between keys it goes evenly, or as the earlier key's then says: ease, ease_in, ease_out, or hold to stay and then jump. Name moments with markers, for sounds. Replaces a clip with the same name whole: get it with list_clips to change it. Look at it with capture and its clip, and check a moment with list_parts. The game shows about 12 poses a second, so a movement shorter than 0.1 seconds may not be seen."
    )]
    fn set_clip(&self, Parameters(set): Parameters<SetClip>) -> CallToolResult {
        self.operate("set_clip", [Operation::SetClip(set)])
    }

    #[tool(description = "Remove a clip.")]
    fn remove_clip(&self, Parameters(remove): Parameters<RemoveClip>) -> CallToolResult {
        self.operate("remove_clip", [Operation::RemoveClip(remove)])
    }

    #[tool(
        description = "Get clips with all their keys and markers, as set_clip takes them. describe_project only names them.",
        annotations(read_only_hint = true)
    )]
    fn list_clips(&self, Parameters(args): Parameters<ListClips>) -> CallToolResult {
        self.answer(|session| {
            let clips = session.clips(args.name.as_deref())?;
            Ok(json!({ "clips": clips }))
        })
    }
}
