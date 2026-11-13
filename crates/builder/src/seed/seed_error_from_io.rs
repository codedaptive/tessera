//! `SeedError` from an I/O error, so the seed's file steps can use `?`.

use super::SeedError;

impl From<std::io::Error> for SeedError {
    fn from(error: std::io::Error) -> Self {
        SeedError::Io(error.to_string())
    }
}
