//! The secret that agents must show.

use std::fmt;

use subtle::ConstantTimeEq as _;
use voxed_core::{Error, Result};

const BYTES: usize = 32;

/// 256 random bits, as 64 hexadecimal digits. Printing it with `{:?}` shows nothing, so that
/// it cannot end up in a log by accident.
#[derive(Clone, PartialEq, Eq)]
pub struct Token(String);

impl Token {
    pub fn random() -> Result<Self> {
        let mut bytes = [0; BYTES];
        getrandom::fill(&mut bytes)
            .map_err(|error| Error::file(format!("no random numbers to be had: {error}")))?;
        Ok(Self(
            bytes.iter().map(|byte| format!("{byte:02x}")).collect(),
        ))
    }

    /// A token as stored. `None` if it was tampered with or cut short.
    pub fn parse(text: &str) -> Option<Self> {
        let whole = text.len() == 2 * BYTES && text.bytes().all(|byte| byte.is_ascii_hexdigit());
        whole.then(|| Self(text.to_owned()))
    }

    /// For the person at the window, and the settings they copy. Never for a log.
    pub fn reveal(&self) -> &str {
        &self.0
    }

    /// Takes the same time however much of it is right.
    pub fn is(&self, given: &str) -> bool {
        self.0.as_bytes().ct_eq(given.as_bytes()).into()
    }
}

impl fmt::Debug for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Token(hidden)")
    }
}
