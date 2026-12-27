//! Which files an export is made of.

use serde::Serialize;

use super::points::{points_in, to_points_file};
use super::rig::{self, to_rig};
use super::{VoxModel, to_vox, to_vox_models};
use crate::document::{Part, Point, Project};
use crate::error::{Error, Result};
use crate::voxels::Built;

pub const VOX_EXTENSION: &str = ".vox";
const POINTS_EXTENSION: &str = ".points.json";
const RIG_EXTENSION: &str = ".rig.json";

/// How much to export, and in how many files.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Choice {
    /// One `.vox` with a model for each part.
    #[default]
    Whole,
    /// Only this part.
    Part(String),
    /// A `.vox` for each part.
    Separate,
}

/// Files that belong together, by name, all for one folder.
pub struct Bundle {
    /// The first is the one to load.
    pub files: Vec<(String, Vec<u8>)>,
    pub parts: Vec<ExportedPart>,
    /// What an earlier export may have left in the folder, which does not belong to this one.
    pub leftovers: Vec<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct ExportedPart {
    pub name: String,
    /// The file, with `#N` for the model in it when there are several.
    pub model: String,
    #[serde(flatten)]
    pub about: VoxModel,
    /// In the exported model's cells.
    pub points: Vec<Point>,
}

/// `stem` is the file name without `.vox`.
pub fn bundle(project: &Project, built: &Built, stem: &str, choice: &Choice) -> Result<Bundle> {
    let mut bundle = match choice {
        Choice::Whole if is_plain(project) => plain(project, built, stem)?,
        Choice::Whole => together(project, built, stem, &project.branch(project.root()?))?,
        Choice::Part(name) => together(project, built, stem, &[project.part_index(name)?])?,
        Choice::Separate => separate(project, built, stem)?,
    };
    let of_parts = project.parts.iter().flat_map(|part| {
        let stem = part_stem(stem, part);
        [VOX_EXTENSION, RIG_EXTENSION].map(|extension| format!("{stem}{extension}"))
    });
    let own = [VOX_EXTENSION, RIG_EXTENSION, POINTS_EXTENSION].map(|e| format!("{stem}{e}"));
    bundle.leftovers = own.into_iter().chain(of_parts).collect();
    let files = &bundle.files;
    bundle
        .leftovers
        .retain(|name| !files.iter().any(|(file, _)| file == name));
    Ok(bundle)
}

/// A model that needs nothing but its voxels and points.
fn is_plain(project: &Project) -> bool {
    match &project.parts[..] {
        [only] => {
            only.mount.is_none()
                && only.joint.is_none()
                && project.poses.is_empty()
                && project.clips.is_empty()
        }
        _ => false,
    }
}

fn plain(project: &Project, built: &Built, stem: &str) -> Result<Bundle> {
    let file = format!("{stem}{VOX_EXTENSION}");
    let vox = to_vox(&built.parts[0].grid, &project.palette)?;
    let part = exported(&project.parts[0], file.clone(), vox.model);
    let points = to_points_file(&part.points, &part.about, &file);
    Ok(Bundle {
        files: vec![
            (file, vox.bytes),
            (format!("{stem}{POINTS_EXTENSION}"), points.into_bytes()),
        ],
        parts: vec![part],
        leftovers: Vec::new(),
    })
}

/// Some parts in one `.vox`, and their rig.
fn together(project: &Project, built: &Built, stem: &str, chosen: &[usize]) -> Result<Bundle> {
    refuse_empty(project, built, chosen)?;
    let file = format!("{stem}{VOX_EXTENSION}");
    let grids = chosen.iter().map(|part| &built.parts[*part].grid);
    let (bytes, models) = to_vox_models(grids, &project.palette)?;
    let written: Vec<rig::Written> = chosen
        .iter()
        .zip(models)
        .enumerate()
        .map(|(number, (part, model))| rig::Written {
            part: &project.parts[*part],
            reference: match chosen.len() {
                1 => file.clone(),
                _ => format!("{file}#{number}"),
            },
            model,
        })
        .collect();
    let name = match chosen {
        [part] if project.parts.len() > 1 => &project.parts[*part].name,
        _ => &project.name,
    };
    let rig = to_rig(name, project, &written);
    Ok(Bundle {
        files: vec![
            (file, bytes),
            (format!("{stem}{RIG_EXTENSION}"), rig.into_bytes()),
        ],
        parts: parts_of(written),
        leftovers: Vec::new(),
    })
}

/// Each part with a rig of its own, and one rig for all of them.
fn separate(project: &Project, built: &Built, stem: &str) -> Result<Bundle> {
    let chosen = project.branch(project.root()?);
    refuse_empty(project, built, &chosen)?;
    let mut files = Vec::new();
    let mut written = Vec::new();
    for number in chosen {
        let part = &project.parts[number];
        let stem = part_stem(stem, part);
        let file = format!("{stem}{VOX_EXTENSION}");
        let vox = to_vox(&built.parts[number].grid, &project.palette)?;
        let one = rig::Written {
            part,
            reference: file.clone(),
            model: vox.model,
        };
        let own = to_rig(&part.name, project, std::slice::from_ref(&one));
        files.push((file, vox.bytes));
        files.push((format!("{stem}{RIG_EXTENSION}"), own.into_bytes()));
        written.push(one);
    }
    let all = to_rig(&project.name, project, &written);
    files.insert(0, (format!("{stem}{RIG_EXTENSION}"), all.into_bytes()));
    Ok(Bundle {
        files,
        parts: parts_of(written),
        leftovers: Vec::new(),
    })
}

fn part_stem(stem: &str, part: &Part) -> String {
    format!("{stem}.{}", part.name)
}

fn refuse_empty(project: &Project, built: &Built, chosen: &[usize]) -> Result<()> {
    let empty = chosen
        .iter()
        .filter(|part| built.parts[**part].grid.count() == 0)
        .map(|part| project.parts[*part].name.as_str());
    let empty: Vec<&str> = empty.collect();
    if empty.is_empty() {
        return Ok(());
    }
    Err(Error::conflict(format!(
        "there are no voxels in {}, and the game cannot load a part without any: add or move \
         shapes into it, or remove the part",
        crate::error::list(empty)
    )))
}

fn parts_of(written: Vec<rig::Written>) -> Vec<ExportedPart> {
    let parts = written.into_iter();
    parts
        .map(|one| exported(one.part, one.reference, one.model))
        .collect()
}

fn exported(part: &Part, model: String, about: VoxModel) -> ExportedPart {
    ExportedPart {
        name: part.name.clone(),
        points: points_in(&about, &part.points),
        model,
        about,
    }
}
