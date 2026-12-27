//! One error type for everything a person or an agent can get wrong.
//!
//! The message says what was wrong **and** what is allowed: an agent has nothing else to
//! correct itself with.

use std::fmt;

pub type Result<T, E = Error> = std::result::Result<T, E>;

/// What kind of mistake it was, so callers need not read the message.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A value or a combination of values that is not allowed.
    Invalid,
    /// A shape, colour or file that does not exist.
    NotFound,
    /// Something is in the way: a taken name, unsaved changes, a changed file.
    Conflict,
    /// Past one of the sizes in `config::limits`.
    TooLarge,
    /// A path outside the folder VoxEd may use.
    OutsideFolder,
    /// The disk said no.
    File,
}

impl Kind {
    pub fn code(self) -> &'static str {
        match self {
            Self::Invalid => "INVALID",
            Self::NotFound => "NOT_FOUND",
            Self::Conflict => "CONFLICT",
            Self::TooLarge => "TOO_LARGE",
            Self::OutsideFolder => "OUTSIDE_FOLDER",
            Self::File => "FILE",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error {
    pub kind: Kind,
    pub message: String,
}

impl Error {
    pub fn new(kind: Kind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
        }
    }

    pub fn invalid(message: impl Into<String>) -> Self {
        Self::new(Kind::Invalid, message)
    }

    pub fn not_found(message: impl Into<String>) -> Self {
        Self::new(Kind::NotFound, message)
    }

    pub fn conflict(message: impl Into<String>) -> Self {
        Self::new(Kind::Conflict, message)
    }

    pub fn too_large(message: impl Into<String>) -> Self {
        Self::new(Kind::TooLarge, message)
    }

    pub fn file(message: impl Into<String>) -> Self {
        Self::new(Kind::File, message)
    }

    /// The same error, saying where it happened.
    pub fn within(self, place: impl fmt::Display) -> Self {
        Self {
            message: format!("{place}: {}", self.message),
            ..self
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.kind.code(), self.message)
    }
}

impl std::error::Error for Error {}

/// `a, b and c`, for listing what is allowed; long lists are cut short.
pub fn list<T: AsRef<str>>(names: impl IntoIterator<Item = T>) -> String {
    const SHOWN: usize = 40;
    let names: Vec<T> = names.into_iter().collect();
    let shown: Vec<&str> = names.iter().take(SHOWN).map(AsRef::as_ref).collect();
    match (shown.as_slice(), names.len()) {
        ([], _) => "none".to_owned(),
        (all, count) if count > SHOWN => format!("{} and {} more", all.join(", "), count - SHOWN),
        ([one], _) => (*one).to_owned(),
        ([first @ .., last], _) => format!("{} and {last}", first.join(", ")),
    }
}
