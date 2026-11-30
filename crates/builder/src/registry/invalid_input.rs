//! The error a registry refusal returns.

use std::io;

/// An `InvalidInput` error carrying `message`.
pub(super) fn invalid_input(message: String) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message)
}
