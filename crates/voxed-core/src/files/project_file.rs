//! Project files: `NAME.voxed.json`.
//!
//! The version goes up only when an older VoxEd would misread a newer file. New optional
//! fields do not need that: an unknown field is an error, so an older VoxEd refuses the file
//! and never drops what it does not know about.

use serde_json::{Map, Value, json};

use super::json;
use crate::document::Project;
use crate::error::{Error, Result};

pub const PROJECT_EXTENSION: &str = ".voxed.json";

const FORMAT: &str = "voxed";
const VERSION: u64 = 1;

pub fn to_text(project: &Project) -> Result<String> {
    let mut file = Map::new();
    file.insert("format".to_owned(), json!(FORMAT));
    file.insert("version".to_owned(), json!(VERSION));
    match serde_json::to_value(project) {
        Ok(Value::Object(fields)) => file.extend(fields),
        _ => return Err(Error::file("the project could not be written as JSON")),
    }
    Ok(json::to_text(&Value::Object(file)))
}

pub fn from_text(text: &str) -> Result<Project> {
    let broken = |error: serde_json::Error| {
        Error::invalid(format!("this is not a valid project file: {error}"))
    };
    let Value::Object(mut file) = serde_json::from_str(text).map_err(broken)? else {
        return Err(Error::invalid("a project file must hold a JSON object"));
    };
    if file.remove("format") != Some(json!(FORMAT)) {
        return Err(Error::invalid(format!(
            "this is not a VoxEd project: \"format\" must be {FORMAT:?}"
        )));
    }
    let version = file.remove("version");
    if version != Some(json!(VERSION)) {
        return Err(Error::invalid(format!(
            "this VoxEd reads version {VERSION} projects, and this one says {}",
            version.unwrap_or_default()
        )));
    }
    let project: Project = serde_json::from_value(Value::Object(file)).map_err(broken)?;
    project.check()?;
    Ok(project)
}
