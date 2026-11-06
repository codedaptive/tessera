//! `ProjectIndexError`'s primary error message.

use std::fmt;

use super::ProjectIndexError;

impl fmt::Display for ProjectIndexError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.error.fmt(f)
    }
}
