//! `file_lines`: a file's lines.

use std::sync::Arc;

use super::ResolutionContext;

/// The lines of the file at `path` (split at `\n` or `\r\n`), shared rather than copied, or `None` when it cannot be
/// read (`ResolutionContext::read_lines`).
pub fn file_lines(ctx: &dyn ResolutionContext, path: &str) -> Option<Arc<[String]>> {
    ctx.read_lines(path)
}
