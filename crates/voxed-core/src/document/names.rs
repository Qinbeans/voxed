//! What shapes, colours and projects may be called.

use crate::config::limits::MAX_NAME;
use crate::error::{Error, Result};

/// Accept a plain name: it is shown in lists, typed in tool calls and stored in files.
pub fn check_name(what: &str, name: &str) -> Result<()> {
    let plain = |c: char| c.is_alphanumeric() || matches!(c, '-' | '_' | '.' | ' ');
    let fits = (1..=MAX_NAME).contains(&name.chars().count());
    if fits && name.trim() == name && name.chars().all(plain) {
        return Ok(());
    }
    Err(Error::invalid(format!(
        "{what} name {name:?} is not allowed: use 1 to {MAX_NAME} letters, digits, spaces, \
         '-', '_' or '.', without spaces at the ends"
    )))
}
