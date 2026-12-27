//! Looking at the model.

use std::collections::BTreeMap;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use rmcp::model::{CallToolResult, ContentBlock};
use rmcp::{tool, tool_router};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};
use voxed_core::Result;
use voxed_core::render::{PictureRequest, Shot};
use voxed_core::session::{Look, Session};

use crate::parameters::{Parameters, PoseArgument, WithArgument};
use crate::server::{VoxedMcp, failure};

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Capture {
    /// Default "sheet": front, right side, top and three-quarter together, at the same scale.
    /// The front is seen from -y.
    view: Option<Shot>,
    /// Instead of view: degrees around the model. 0 is the front, 90 the right side (+x), 180
    /// the back.
    yaw: Option<f64>,
    /// With yaw: degrees above the horizon, -90 to 90. 90 looks straight down.
    pitch: Option<f64>,
    /// Default 1 fits the whole model; 4 shows a quarter of its width. 0.1 to 50.
    zoom: Option<f64>,
    /// The point [x, y, z] to put in the middle, for zooming in on a detail. Default: the
    /// middle of the model.
    look_at: Option<[f64; 3]>,
    /// Side of the square picture in pixels, 128 to 2048. Default 1024 for a sheet, else 768.
    size: Option<u32>,
    /// Draw the edges between voxels, for counting them.
    #[serde(default)]
    grid: bool,
    /// Mark the named points, on top of the model.
    #[serde(default)]
    points: bool,
    /// Show the parts in this pose: its name, or one written out, such as
    /// {"stock": {"turn": [0, 0, 180]}}. Default: as modelled.
    #[serde(default)]
    #[schemars(with = "Option<PoseArgument>")]
    pose: Option<Value>,
    /// Show only these parts.
    #[serde(default)]
    parts: Vec<String>,
    /// Leave out these parts, and what sits on them.
    #[serde(default)]
    hide: Vec<String>,
    /// Show the model with parts from other files, without changing it: per part or point, a
    /// file made with save_part, such as {"barrel": "parts/barrel_long.voxed.json"}, or
    /// {"file": ..., "from_part": ...}. An empty point works too, and null shows the model
    /// without that part.
    #[serde(default)]
    #[schemars(with = "BTreeMap<String, WithArgument>")]
    with: BTreeMap<String, Value>,
    /// Also save the picture here, ending in .png.
    file: Option<String>,
}

impl Capture {
    fn take(&self, session: &Session) -> Result<CallToolResult> {
        let request = PictureRequest {
            view: self.view,
            yaw: self.yaw,
            pitch: self.pitch,
            zoom: self.zoom,
            look_at: self.look_at,
            size: self.size,
            grid: self.grid,
            points: self.points,
        };
        let look = Look {
            pose: self.pose.clone(),
            parts: self.parts.clone(),
            hide: self.hide.clone(),
            with: self.with.clone(),
        };
        let captured = session.capture(&request.options()?, &look)?;
        let picture = captured.picture;
        let png = picture.image.to_png()?;
        let mut about = json!({ "panels": picture.panels });
        if !captured.arrivals.is_empty() {
            about["with"] = json!(captured.arrivals);
        }
        if let Some(file) = &self.file {
            about["file"] = json!(session.write_picture(file, &png)?.file);
        }
        Ok(CallToolResult::success(vec![
            ContentBlock::image(STANDARD.encode(png), "image/png"),
            ContentBlock::text(about.to_string()),
        ]))
    }
}

#[tool_router(router = picture_tools, vis = "pub(crate)")]
impl VoxedMcp {
    #[tool(
        description = "Take a picture of the model, all parts together unless parts or hide says otherwise, and return it as an image, with the axes and coordinate ranges drawn on. There is no perspective, so sizes can be compared. Look after every few changes."
    )]
    fn capture(&self, Parameters(args): Parameters<Capture>) -> CallToolResult {
        self.shared()
            .with(|session| args.take(session))
            .unwrap_or_else(|error| failure(&error))
    }
}
