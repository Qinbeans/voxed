//! Commands on one project file. A person typed the paths, so any folder is fine here; only
//! the MCP server is kept to one.

use std::path::Path;

use serde::Serialize;
use voxed_core::export::Choice;
use voxed_core::render::PictureRequest;
use voxed_core::session::{Look, Session};
use voxed_core::{Error, Result};

pub fn describe(project: &Path) -> Result<()> {
    print(&open(project)?.describe()?)
}

pub fn capture(project: &Path, output: &Path, request: &PictureRequest, look: &Look) -> Result<()> {
    let picture = open(project)?.capture(request, look)?.picture;
    let (folder, name) = split(output)?;
    print(&Session::new(folder)?.write_picture(name, &picture.image.to_png()?)?)
}

pub fn parts(project: &Path, pose: Option<String>, details: bool) -> Result<()> {
    let parts = open(project)?.parts(pose.map(Into::into).as_ref(), None)?;
    if details {
        print(&parts)
    } else {
        print(&parts.brief())
    }
}

pub fn check(project: &Path, part: Option<&str>, voxel_metres: Option<f64>) -> Result<()> {
    print(&open(project)?.check(part, voxel_metres)?)
}

pub fn save_part(
    project: &Path,
    part: &str,
    output: &Path,
    with_attached: bool,
    overwrite: bool,
) -> Result<()> {
    let (folder, name) = split(output)?;
    let session = open(project)?;
    print(&session.save_part_to(folder, part, name, with_attached, overwrite)?)
}

pub fn export(project: &Path, output: &Path, choice: &Choice) -> Result<()> {
    let (folder, name) = split(output)?;
    print(&open(project)?.export_to(folder, name, choice)?)
}

fn open(project: &Path) -> Result<Session> {
    let (folder, name) = split(project)?;
    let mut session = Session::new(folder)?;
    session.open(name, false)?;
    Ok(session)
}

/// The folder a file is in, and its name.
fn split(path: &Path) -> Result<(&Path, &str)> {
    let name = path.file_name().and_then(|name| name.to_str());
    let name = name.ok_or_else(|| Error::invalid(format!("{path:?} is not a file name")))?;
    let folder = path
        .parent()
        .filter(|folder| !folder.as_os_str().is_empty());
    Ok((folder.unwrap_or(Path::new(".")), name))
}

fn print(value: &impl Serialize) -> Result<()> {
    let text = serde_json::to_string_pretty(value)
        .map_err(|error| Error::file(format!("cannot write the answer: {error}")))?;
    println!("{text}");
    Ok(())
}
