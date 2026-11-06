//! `ProjectIndexError`'s original typed store cause.

use std::error::Error;

use super::ProjectIndexError;

impl Error for ProjectIndexError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.error)
    }
}
