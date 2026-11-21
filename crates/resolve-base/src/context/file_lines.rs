//! `file_lines`: a file's lines.

use std::sync::Arc;

use super::ResolutionContext;

/// The lines of the file at `path` (split at `\n` or `\r\n`), shared rather than copied, or `None` when it cannot be
/// read (`ResolutionContext::read_lines`).
pub fn file_lines(ctx: &dyn ResolutionContext, path: &str) -> Option<Arc<[String]>> {
    ctx.read_lines(path)
}

/// `text` split at `\n`, one trailing `\r` dropped from each line: the split every `read_lines` makes.
pub(crate) fn split_lines(text: &str) -> Arc<[String]> {
    text.split('\n').map(|l| l.strip_suffix('\r').unwrap_or(l).to_string()).collect()
}
