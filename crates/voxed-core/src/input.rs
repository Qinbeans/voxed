//! Reading JSON that an agent or a person wrote, with errors that name the field.

use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::error::{Error, Result};

pub fn read<T: DeserializeOwned>(value: Value) -> Result<T> {
    serde_path_to_error::deserialize(value).map_err(|error| {
        let field = error.path().to_string();
        let problem = error.inner();
        // "." is the whole value: a missing or unknown field, which the message names itself.
        Error::invalid(match field.as_str() {
            "." | "?" => problem.to_string(),
            _ => format!("`{field}`: {problem}"),
        })
    })
}
