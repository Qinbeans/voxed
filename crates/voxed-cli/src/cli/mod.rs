//! The command line's arguments.

use std::path::PathBuf;

use clap::{Args, Parser, Subcommand, ValueEnum};
use serde_json::Value;
use voxed_core::render::{PictureRequest, Shot};
use voxed_core::session::Look;

#[derive(Parser)]
#[command(
    name = "voxed",
    version,
    about = "VoxEd: voxel models from shapes, without a window"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    /// Serve the editor to an AI agent over stdio (Model Context Protocol)
    Mcp {
        /// The only folder the agent may read and write in, with everything below it
        #[arg(long, value_name = "FOLDER", default_value = ".")]
        root: PathBuf,
    },
    /// Print what is in a project, as JSON
    Describe {
        /// A .voxed.json file
        project: PathBuf,
    },
    /// Draw a project to a PNG
    Capture {
        /// A .voxed.json file
        project: PathBuf,
        /// The .png to write
        output: PathBuf,
        #[command(flatten)]
        picture: PictureArgs,
        #[command(flatten)]
        look: LookArgs,
    },
    /// List a project's parts with their sizes, and the names of the poses, as JSON
    Parts {
        /// A .voxed.json file
        project: PathBuf,
        /// As they are in this pose
        #[arg(long)]
        pose: Option<String>,
        /// Also bounds, joints, points, where parts overlap, and the poses
        #[arg(long)]
        details: bool,
    },
    /// Print a model's size, voxels, triangles, loose voxels and unused colours, as JSON
    Check {
        /// A .voxed.json file
        project: PathBuf,
        /// Only this part
        #[arg(long, value_name = "NAME")]
        part: Option<String>,
        /// The side of one voxel in metres [default: 0.0025]
        #[arg(long, value_name = "METRES")]
        voxel_metres: Option<f64>,
    },
    /// Write one part to a project file of its own, to be exchanged into others
    SavePart {
        /// A .voxed.json file
        project: PathBuf,
        /// The part's name
        part: String,
        /// The .voxed.json to write
        output: PathBuf,
        /// Also what sits on the part
        #[arg(long)]
        with_attached: bool,
        /// Replace a file that is there already
        #[arg(long)]
        overwrite: bool,
    },
    /// Write a project as a MagicaVoxel .vox for the game
    Export {
        /// A .voxed.json file
        project: PathBuf,
        /// The .vox to write. How the parts fit together goes beside it, as .rig.json
        output: PathBuf,
        /// Only this part
        #[arg(long, value_name = "NAME", conflicts_with = "separate")]
        part: Option<String>,
        /// Every part in a file of its own, named after the output and the part
        #[arg(long)]
        separate: bool,
    },
}

#[derive(Args)]
pub struct PictureArgs {
    /// One view instead of a sheet of four
    #[arg(long, conflicts_with_all = ["yaw", "pitch"])]
    view: Option<ViewArg>,
    /// Degrees around the model: 0 front, 90 right side
    #[arg(long, allow_negative_numbers = true)]
    yaw: Option<f64>,
    /// Degrees above the horizon: 90 looks straight down
    #[arg(long, allow_negative_numbers = true)]
    pitch: Option<f64>,
    /// 1 fits the whole model
    #[arg(long)]
    zoom: Option<f64>,
    /// Side of the picture in pixels
    #[arg(long)]
    size: Option<u32>,
    /// Draw the edges between voxels
    #[arg(long)]
    grid: bool,
    /// Mark the project's named points
    #[arg(long)]
    points: bool,
}

#[derive(Args)]
pub struct LookArgs {
    /// Show the parts in this pose
    #[arg(long)]
    pose: Option<String>,
    /// Show only this part; may be given several times
    #[arg(long, value_name = "NAME", conflicts_with = "hide")]
    part: Vec<String>,
    /// Leave out this part and what sits on it; may be given several times
    #[arg(long, value_name = "NAME")]
    hide: Vec<String>,
    /// Show a clip as a strip of moments
    #[arg(long, value_name = "NAME")]
    clip: Option<String>,
    /// With --clip: only this moment, in seconds
    #[arg(long, value_name = "SECONDS", requires = "clip")]
    at: Option<f64>,
    /// Show another part there, from a file in the project's folder or below; without a file,
    /// leave the part out. May be given several times
    #[arg(long, value_name = "PART=FILE", value_parser = with)]
    with: Vec<(String, Value)>,
}

fn with(given: &str) -> Result<(String, Value), String> {
    let (part, file) = given
        .split_once('=')
        .ok_or("give a part or point, = and a file, such as barrel=parts/long.voxed.json")?;
    let file = if file.is_empty() {
        Value::Null
    } else {
        file.into()
    };
    Ok((part.to_owned(), file))
}

impl From<LookArgs> for Look {
    fn from(args: LookArgs) -> Self {
        Self {
            pose: args.pose.map(Into::into),
            parts: args.part,
            hide: args.hide,
            with: args.with.into_iter().collect(),
            clip: args.clip,
            at: args.at,
            times: Vec::new(),
        }
    }
}

#[derive(Clone, Copy, ValueEnum)]
enum ViewArg {
    Sheet,
    Front,
    Back,
    Left,
    Right,
    Top,
    Bottom,
    ThreeQuarter,
}

impl From<PictureArgs> for PictureRequest {
    fn from(args: PictureArgs) -> Self {
        let view = args.view.map(|view| match view {
            ViewArg::Sheet => Shot::Sheet,
            ViewArg::Front => Shot::Front,
            ViewArg::Back => Shot::Back,
            ViewArg::Left => Shot::Left,
            ViewArg::Right => Shot::Right,
            ViewArg::Top => Shot::Top,
            ViewArg::Bottom => Shot::Bottom,
            ViewArg::ThreeQuarter => Shot::ThreeQuarter,
        });
        Self {
            view,
            yaw: args.yaw,
            pitch: args.pitch,
            zoom: args.zoom,
            look_at: None,
            size: args.size,
            grid: args.grid,
            points: args.points,
        }
    }
}
