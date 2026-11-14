//! `OrphansError`'s `Display`: the message alone.

use super::OrphansError;
use std::fmt;

impl fmt::Display for OrphansError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Store(err) => err.fmt(f),
            Self::MentionSearchIncomplete(message) | Self::Search(message) => f.write_str(message),
        }
    }
}
