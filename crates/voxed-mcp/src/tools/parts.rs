//! Parts, what sits on what, and poses.

use rmcp::model::CallToolResult;
use rmcp::{tool, tool_router};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::Value;
use voxed_core::Error;
use voxed_core::operations::{
    AddPart, EditPart, ExchangePart, MoveShapes, Operation, RemovePart, RemovePose, SetPose,
    SplitShape,
};
use voxed_core::session::{PartsSummary, Session};

use crate::parameters::{Parameters, PoseArgument};
use crate::server::VoxedMcp;

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ListParts {
    /// Look at the parts in this pose: its name, or one written out, such as
    /// {"stock": {"turn": [0, 0, 180]}}. Default: as modelled.
    #[serde(default)]
    #[schemars(with = "Option<PoseArgument>")]
    pose: Option<Value>,
    /// Look at them at a moment of this clip instead, which shows what is in the way then.
    clip: Option<String>,
    /// With clip: the moment, in seconds. Default: its start.
    at: Option<f64>,
    /// Also list each part's bounds, voxels, joint and points, where parts overlap, and what the
    /// poses are. That is long for a model with many parts.
    #[serde(default)]
    details: bool,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct SavePart {
    /// The part to save. The project keeps it.
    part: String,
    /// The file to write, ending in .voxed.json, such as "parts/barrel_long.voxed.json".
    file: String,
    /// Also write what sits on the part.
    #[serde(default)]
    with_attached: bool,
    /// Replace a file that is there already.
    #[serde(default)]
    overwrite: bool,
}

#[tool_router(router = part_tools, vis = "pub(crate)")]
impl VoxedMcp {
    #[tool(
        description = "Add a part, such as a stock, that sits on a point of another part: an empty one, or one from a file made with save_part. All parts use the same coordinates, so model it where it belongs. Fill it with add_shape and its part, or with move_shapes. A cut or recolor changes only its own part. Each part may be 255 voxels on each side."
    )]
    fn add_part(&self, Parameters(add): Parameters<AddPart>) -> CallToolResult {
        self.operate("add_part", [Operation::AddPart(add)])
    }

    #[tool(
        description = "Rename a part, put it on another point (it moves there with all that sits on it), or say what it turns about."
    )]
    fn edit_part(&self, Parameters(edit): Parameters<EditPart>) -> CallToolResult {
        self.operate("edit_part", [Operation::EditPart(edit)])
    }

    #[tool(
        description = "Remove a part with its shapes. To keep them, use move_shapes first. undo brings it back."
    )]
    fn remove_part(&self, Parameters(remove): Parameters<RemovePart>) -> CallToolResult {
        self.operate("remove_part", [Operation::RemovePart(remove)])
    }

    #[tool(
        description = "List the parts, each after the one it sits on, with its size and how many other parts it overlaps, which is having voxels in the same cells; and the names of the poses and clips. details: true adds the rest: bounds, voxels, joints, points with what sits on them, where parts overlap, and the poses. With a pose, everything is as it is in that pose, which shows whether a folded stock clears the rest and how long the model is then.",
        annotations(read_only_hint = true)
    )]
    fn list_parts(&self, Parameters(args): Parameters<ListParts>) -> CallToolResult {
        let parts = |session: &mut Session| {
            if args.clip.is_none() && args.at.is_some() {
                return Err(Error::invalid("at is a moment of a clip: give clip too"));
            }
            let clip = args.clip.as_deref();
            let moment = clip.map(|clip| (clip, args.at.unwrap_or_default()));
            session.parts(args.pose.as_ref(), moment)
        };
        if args.details {
            self.answer(parts)
        } else {
            self.answer(|session| parts(session).map(PartsSummary::brief))
        }
    }

    #[tool(
        description = "Put a part from another project file in place of one: a longer barrel, another stock. Its mount goes onto the point the old one sat on, turned as the point says. It keeps the old part's name, so poses still work, and brings its own poses and movement in clips if the file has any. What sat on the old part goes to the points with the same names; what finds none is removed and returned as left_off. Colors and shape ids that clash get new names, which are returned. undo brings everything back. To only look at it, use capture and its with."
    )]
    fn exchange_part(&self, Parameters(change): Parameters<ExchangePart>) -> CallToolResult {
        self.operate("exchange_part", [Operation::ExchangePart(change)])
    }

    #[tool(
        description = "Write one part to a project file of its own, with the place it is mounted by, so that exchange_part, add_part and capture's with can take it from there. Open that file to make a variant of it."
    )]
    fn save_part(&self, Parameters(save): Parameters<SavePart>) -> CallToolResult {
        self.answer(|session| {
            session.save_part(&save.part, &save.file, save.with_attached, save.overwrite)
        })
    }

    #[tool(
        description = "Put shapes in another part, where they stay in the same places and the same order. Name many at once with *, such as [\"stock*\", \"butt*\"]. A cut or recolor works only in the part it is in, so move it with what it changes; those that do nothing any more are returned with a warning."
    )]
    fn move_shapes(&self, Parameters(change): Parameters<MoveShapes>) -> CallToolResult {
        self.operate("move_shapes", [Operation::MoveShapes(change)])
    }

    #[tool(
        description = "Cut a shape in two pieces without changing the model, to put them in different parts: a box anywhere, a cylinder across its length, a wedge across its width, painted voxels, and a row between two of its copies."
    )]
    fn split_shape(&self, Parameters(split): Parameters<SplitShape>) -> CallToolResult {
        self.operate("split_shape", [Operation::SplitShape(split)])
    }

    #[tool(
        description = "Name a way for the parts to stand, such as a stock folded: per part, a turn around its joint and a move. The model itself does not change. Look at it with capture and its pose, and check it with list_parts. export writes the poses."
    )]
    fn set_pose(&self, Parameters(set): Parameters<SetPose>) -> CallToolResult {
        self.operate("set_pose", [Operation::SetPose(set)])
    }

    #[tool(description = "Remove a pose.")]
    fn remove_pose(&self, Parameters(remove): Parameters<RemovePose>) -> CallToolResult {
        self.operate("remove_pose", [Operation::RemovePose(remove)])
    }
}
