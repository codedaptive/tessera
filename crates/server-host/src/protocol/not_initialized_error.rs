//! The named error a CLI control request is answered with when its index is not initialized.

use ::server_core::protocol::{ErrorCode, NOT_INITIALIZED};
use std::path::Path;

/// The error for a CLI request whose index at `at` is not initialized (or does not cover the command's start,
/// `at` then being the start): invalid params, "CodeGraph not initialized in <at>", named `NOT_INITIALIZED` so
/// the CLI prints its command's own text.
pub(super) fn not_initialized_error(at: &Path) -> (ErrorCode, String, Option<&'static str>) {
    let message = format!("CodeGraph not initialized in {}", at.display());
    (ErrorCode::InvalidParams, message, Some(NOT_INITIALIZED))
}
